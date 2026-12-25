# ricemath-gum, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-gum/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-gum/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-gum/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-gum/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-gum/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#vb)

Every measurement is a little wrong. A ruler, a scale or a sensor never gives the exact value.
This library tells you how wrong a result can be.
You give it the size of the small errors in each measured value and the rule that turns them into a result.
It gives back one number: how far the result can be from the true value.
For example, you measure a box that is 2 m long and 3 m wide, and each side is wrong by about 0.1 m.
The library tells you how wrong the area of 6 square metres can be.
Laboratories, engineers and scientists use it to report results that other people can trust.

In Excel you call each function as a formula in a cell, with the name `GUM.<FUNCTION>`. There are two add-ins: an Office add-in and an XLL.

## Install

The add-ins are in this repository only. They are in no registry and not in AppSource.

Which one to choose:

- **Office add-in** (this page): it works in Excel on the web, Mac and Windows. It needs a local web server for the files. It uses the WebAssembly build of the library.
- **XLL** (Windows desktop Excel, 64-bit only): it runs in the Excel process and needs no web server. Read [the XLL page](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel-xll.md) for its install steps. Load only one of the two at a time.

Install the Office add-in from a checkout:

1. Build the WebAssembly module and the add-in files. The commands are in [Build and sideload](#build-and-sideload).
2. Serve the folder `target/excel/dist` over HTTPS on `localhost:3000`.
3. In Excel, use **Insert > Add-ins > Upload My Add-in** and choose `target/excel/dist/excel/manifest.xml`.
4. Type `=GUM.NORMAL_CDF(1)` in a cell. The result is 0.841344746069.

There is no import line. After the add-in loads, every `GUM.` name works in every sheet.

## Quick start

Type these formulas in cells:

```text
=GUM.COMBINED_STANDARD_UNCERTAINTY({3,2},{0.1,0.2})
=GUM.NORMAL_QUANTILE(-1)
```

The first formula gives one number. The second gives the error `#NUM!`: a probability of -1 is not valid. Hover over the cell to read `p: must be finite and strictly between 0 and 1`. The checked results are in [the example script](#example).

## Functions

The namespace is `GUM`. Each section has the formula, the inputs, the result, the errors and a checked example.

- A range is read row by row. Two ranges that must pair must have the same length. An n by n matrix has n squared cells.
- Model numbers are 0 (sum), 1 (product) and 2 (sum of squares). Indices start at zero.
- Give random seeds and bits as text in quotes, such as `"1"`, to keep all 64 bits.
- Excel has no infinity. Use a large finite number of degrees of freedom. For a normal coverage factor use `=GUM.NORMAL_QUANTILE((1+p)/2)`.
- A row result spills to the right. A matrix result spills down and right. Leave the cells empty.
- A list can have at most 16,777,216 values.
- The commas in the formulas depend on your locale: some locales use a semicolon.

- [`GUM.COMBINED_STANDARD_UNCERTAINTY`](#combined_standard_uncertainty)
- [`GUM.COMBINED_STANDARD_UNCERTAINTY_CORRELATED`](#combined_standard_uncertainty_correlated)
- [`GUM.COMBINED_STANDARD_UNCERTAINTY_COVARIANCE`](#combined_standard_uncertainty_covariance)
- [`GUM.OUTPUT_COVARIANCE`](#output_covariance)
- [`GUM.OUTPUT_CORRELATION`](#output_correlation)
- [`GUM.SENSITIVITY_COEFFICIENTS`](#sensitivity_coefficients)
- [`GUM.MIXED_DERIVATIVES`](#mixed_derivatives)
- [`GUM.NORMAL_CDF`](#normal_cdf)
- [`GUM.NORMAL_QUANTILE`](#normal_quantile)
- [`GUM.UNIFORM_OPEN`](#uniform_open)
- [`GUM.SAMPLE`](#sample)
- [`GUM.SECOND_ORDER_STANDARD_UNCERTAINTY`](#second_order_standard_uncertainty)
- [`GUM.STUDENT_T_CDF`](#student_t_cdf)
- [`GUM.STUDENT_T_QUANTILE`](#student_t_quantile)
- [`GUM.COVERAGE_FACTOR_TRAPEZOIDAL`](#coverage_factor_trapezoidal)
- [`GUM.COVERAGE_PROBABILITY_TRAPEZOIDAL`](#coverage_probability_trapezoidal)
- [`GUM.COVERAGE_FACTOR_ARCSINE`](#coverage_factor_arcsine)
- [`GUM.COVERAGE_FACTOR`](#coverage_factor)
- [`GUM.EXPANDED_UNCERTAINTY`](#expanded_uncertainty)
- [`GUM.COVERAGE_PROBABILITY`](#coverage_probability)
- [`GUM.COVERAGE_REGION_PROBABILITY`](#coverage_region_probability)
- [`GUM.COVERAGE_REGION_FACTOR`](#coverage_region_factor)
- [`GUM.TYPE_A_EVALUATION`](#type_a_evaluation)
- [`GUM.TYPE_A_COVARIANCE_OF_MEANS`](#type_a_covariance_of_means)
- [`GUM.TYPE_A_CORRELATION`](#type_a_correlation)
- [`GUM.MC_SUMMARY`](#mc_summary)
- [`GUM.GUM_VALIDATION`](#gum_validation)
- [`GUM.MC_MULTIVARIATE_SUMMARY`](#mc_multivariate_summary)
- [`GUM.MC_COVERAGE_REGION_FACTOR`](#mc_coverage_region_factor)
- [`GUM.MONTE_CARLO_FIXED`](#monte_carlo_fixed)
- [`GUM.MONTE_CARLO_FIXED_CORRELATED`](#monte_carlo_fixed_correlated)
- [`GUM.MONTE_CARLO_ADAPTIVE`](#monte_carlo_adaptive)
- [`GUM.EFFECTIVE_DEGREES_OF_FREEDOM`](#effective_degrees_of_freedom)
- [`GUM.TYPE_B_DEGREES_OF_FREEDOM`](#type_b_degrees_of_freedom)
- [`GUM.TYPE_B_RECTANGULAR`](#type_b_rectangular)
- [`GUM.TYPE_B_TRIANGULAR`](#type_b_triangular)
- [`GUM.TYPE_B_ARCSINE`](#type_b_arcsine)
- [`GUM.TYPE_B_TRAPEZOIDAL`](#type_b_trapezoidal)
- [`GUM.TYPE_B_CURVILINEAR_TRAPEZOIDAL`](#type_b_curvilinear_trapezoidal)
- [`GUM.UNCERTAINTY_BUDGET`](#uncertainty_budget)
- [`GUM.UNCERTAINTY_CONTRIBUTIONS`](#uncertainty_contributions)
- [`GUM.CONTRIBUTION_SHARES`](#contribution_shares)
- [`GUM.RELATIVE_UNCERTAINTY_POWER_MODEL`](#relative_uncertainty_power_model)
- [`GUM.CONFORMITY_PROBABILITY`](#conformity_probability)
- [`GUM.NONCONFORMANCE_PROBABILITY`](#nonconformance_probability)
- [`GUM.ACCEPTANCE_LIMITS`](#acceptance_limits)
- [`GUM.GUARD_BAND_SIMPLE`](#guard_band_simple)
- [`GUM.ACCEPTANCE_LIMITS_GUARDED`](#acceptance_limits_guarded)
- [`GUM.CONFORMITY_DECISION`](#conformity_decision)
- [`GUM.MEASUREMENT_CAPABILITY_INDEX`](#measurement_capability_index)
- [`GUM.TEST_UNCERTAINTY_RATIO`](#test_uncertainty_ratio)
- [`GUM.CONSUMER_RISK`](#consumer_risk)
- [`GUM.PRODUCER_RISK`](#producer_risk)
- [`GUM.EN_NUMBER`](#en_number)
- [`GUM.ZETA_SCORE`](#zeta_score)
- [`GUM.Z_SCORE`](#z_score)
- [`GUM.Z_PRIME_SCORE`](#z_prime_score)
- [`GUM.SCORE_CLASS`](#score_class)
- [`GUM.DEGREE_OF_EQUIVALENCE`](#degree_of_equivalence)
- [`GUM.PAIRWISE_DEGREE_OF_EQUIVALENCE`](#pairwise_degree_of_equivalence)
- [`GUM.DEGREE_OF_EQUIVALENCE_TO_WEIGHTED_MEAN`](#degree_of_equivalence_to_weighted_mean)
- [`GUM.CONSISTENCY_CHI_SQUARE`](#consistency_chi_square)
- [`GUM.CONSENSUS_DERSIMONIAN_LAIRD`](#consensus_dersimonian_laird)
- [`GUM.CONSENSUS_MANDEL_PAULE`](#consensus_mandel_paule)

### `COMBINED_STANDARD_UNCERTAINTY`

**In plain words:** Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. Use it when the inputs are not linked to each other.

- **Call:** `=GUM.COMBINED_STANDARD_UNCERTAINTY(c, u)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `c` | range | output unit per input unit | Nonempty finite sensitivities, output unit per input unit, row by row |
| `u` | range | input unit | Finite standard uncertainties >= 0 in input units, same length as c. |

- **Result:** Combined standard uncertainty in output units. Excel uses double precision only: there is no single-precision call.
- **Errors:** It fails when: an input is not finite (NaN or infinity), a standard uncertainty is negative, a list is empty, or the lists have different lengths. `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.COMBINED_STANDARD_UNCERTAINTY({3,2},{0.1,0.2})
  ```

  ```text
  0.500000000000
  ```
- **Method:** It adds the squares of each coefficient times its uncertainty and takes the square root.

### `COMBINED_STANDARD_UNCERTAINTY_CORRELATED`

**In plain words:** Tells you how uncertain a result is when some inputs are linked to each other. You give the strength of each link as a correlation number.

- **Call:** `=GUM.COMBINED_STANDARD_UNCERTAINTY_CORRELATED(c, u, r)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `c` | range | output unit per input unit | Nonempty finite sensitivities, output unit per input unit, row by row |
| `u` | range | input unit | Finite standard uncertainties >= 0 in input units, same length as c |
| `r` | range | none | Unitless n by n symmetric correlations in [-1, 1], diagonal 1, row by row. |

- **Result:** Combined standard uncertainty in output units. Excel uses double precision only: there is no single-precision call.
- **Errors:** It fails when: an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is not 1, a value is outside -1 to 1, or the matrix gives a negative variance. `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.COMBINED_STANDARD_UNCERTAINTY_CORRELATED({3,2},{0.1,0.2},{1,0.5;0.5,1})
  ```

  ```text
  0.608276253030
  ```
- **Method:** It adds the products of two coefficients, two uncertainties and their correlation for every pair of inputs, then takes the square root.

### `COMBINED_STANDARD_UNCERTAINTY_COVARIANCE`

**In plain words:** Tells you how uncertain a result is when you know the covariance table of the inputs. Use it when you have covariances and not correlations.

- **Call:** `=GUM.COMBINED_STANDARD_UNCERTAINTY_COVARIANCE(c, v)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `c` | range | output unit per input unit | Nonempty finite sensitivities, output unit per input unit, row by row |
| `v` | range | input unit squared | Finite symmetric n by n covariances in input-unit products, diagonal >= 0, row by row. |

- **Result:** Combined standard uncertainty in output units. Excel uses double precision only: there is no single-precision call.
- **Errors:** It fails when: an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is negative, or the matrix gives a negative variance. `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.COMBINED_STANDARD_UNCERTAINTY_COVARIANCE({3,2},{0.01,0.002;0.002,0.04})
  ```

  ```text
  0.523450093132
  ```
- **Method:** It adds the products of two coefficients and their covariance for every pair of inputs, then takes the square root.

### `OUTPUT_COVARIANCE`

**In plain words:** Tells you how the uncertainties of several results are linked. Use it when one set of inputs gives more than one result.

- **Call:** `=GUM.OUTPUT_COVARIANCE(c, m, v)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `c` | range | output unit per input unit | Nonempty finite m by n sensitivities in output unit per input unit, row by row |
| `m` | number | none | Unitless integer output count from 1 through 4294967295 |
| `v` | range | input unit squared | Finite symmetric n by n covariances in input-unit products, diagonal >= 0, row by row. |

- **Result:** The m by m output covariances in output-unit products, row by row as a column. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.OUTPUT_COVARIANCE({1,2;3,4},2,{0.01,0;0,0.04})
  ```

  ```text
  0.170000000000
  0.350000000000
  0.350000000000
  0.730000000000
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `OUTPUT_CORRELATION`

**In plain words:** Tells you how strongly the errors of several results move together, from -1 to 1. Use it with a covariance matrix of the results.

- **Call:** `=GUM.OUTPUT_CORRELATION(u_y, m)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `u_y` | number | output unit squared | Finite symmetric m by m covariances in output-unit products, positive diagonal |
| `m` | number | none | Unitless integer output count in 1..4294967295. |

- **Result:** Unitless correlations row by row as a column. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.OUTPUT_CORRELATION({0.5,0.1;0.1,0.4},2)
  ```

  ```text
  1.00000000000
  0.223606797750
  0.223606797750
  1.00000000000
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `SENSITIVITY_COEFFICIENTS`

**In plain words:** Tells you how much the result changes when you change one input a little. It does this for every input, and it also gives you the result itself. You write the model one time and the library does the rest.

- **Call:** `=GUM.SENSITIVITY_COEFFICIENTS(model, x)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `model` | number | none | Unitless model integer: 0 sum, 1 product, 2 sum of squares |
| `x` | range | input unit | Nonempty finite input estimates in input units, row by row. |

- **Result:** One row: value in output units, then c in output unit per input unit. Excel uses double precision only: there is no single-precision call.
- **Errors:** It fails when: an input is not finite, `x` is empty, a buffer has the wrong length, or the model gives a value that is not finite. `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.SENSITIVITY_COEFFICIENTS(1,{2,3})
  ```

  ```text
  6.00000000000 3.00000000000 2.00000000000
  ```
- **Method:** It runs the model once for each input with dual numbers, which gives exact derivatives and needs no step size.

### `MIXED_DERIVATIVES`

**In plain words:** Tells you how the result changes when you change two inputs together. You need it when the first-order sensitivities are not enough.

- **Call:** `=GUM.MIXED_DERIVATIVES(model, x, i, j)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `model` | number | none | Unitless model integer: 0 sum, 1 product, 2 sum of squares |
| `x` | range | input unit | Nonempty finite input estimates in input units, row by row |
| `i` | number | none | Unitless integer input index in 0..x.length-1 |
| `j` | number | none | Unitless integer input index in 0..x.length-1; may equal i. |

- **Result:** One row: value, d_i, d_j, d_ii, d_ij, d_jj; output units divided by differentiated input units. Excel uses double precision only: there is no single-precision call.
- **Errors:** It fails when: an input is not finite, `x` is empty, `i` or `j` is not less than the length of `x`, the work list has the wrong length, or the model gives a value that is not finite. `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.MIXED_DERIVATIVES(1,{2,3},0,1)
  ```

  ```text
  6.00000000000 3.00000000000 2.00000000000 0.00000000000 1.00000000000 0.00000000000
  ```
- **Method:** It runs the model with jets, which carry the derivatives through each step of the calculation.

### `NORMAL_CDF`

**In plain words:** Tells you how likely it is that a normal value is at or below a given number. The number is counted in standard deviations from the mean.

- **Call:** `=GUM.NORMAL_CDF(z)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `z` | number | none | Unitless normal variate, not NaN; infinities allowed. |

- **Result:** Unitless probability in [0, 1]. Excel uses double precision only: there is no single-precision call.
- **Errors:** It fails when: `z` is NaN. `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.NORMAL_CDF(1.96)
  ```

  ```text
  0.975002104852
  ```
- **Method:** It evaluates the normal distribution function with the error function.

### `NORMAL_QUANTILE`

**In plain words:** Tells you which value has a given share of the normal values below it. It is the opposite of `normal_cdf`.

- **Call:** `=GUM.NORMAL_QUANTILE(p)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | number | none | Finite unitless probability strictly between 0 and 1. |

- **Result:** Unitless normal variate. Excel uses double precision only: there is no single-precision call.
- **Errors:** It fails when: `p` is not finite, or is 0 or 1 or outside that range. `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.NORMAL_QUANTILE(0.975)
  ```

  ```text
  1.95996398454
  ```
- **Method:** It inverts the normal distribution function with a rational approximation and a refinement step.

### `UNIFORM_OPEN`

**In plain words:** Turns random bits into a random number between 0 and 1. The number is never exactly 0 and never exactly 1.

- **Call:** `=GUM.UNIFORM_OPEN(bits)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `bits` | text (digits) | none | Unitless u64 digit text in 0..18446744073709551615. |

- **Result:** Unitless value strictly between 0 and 1. Excel uses double precision only: there is no single-precision call.
- **Errors:** It fails when: it never fails. `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.UNIFORM_OPEN("1")
  ```

  ```text
  1.11022302463e-16
  ```
- **Method:** It uses the top bits of the integer and adds one half, so that the value is exact.

### `SAMPLE`

**In plain words:** Draws one random value from a distribution that you describe. Use it to try one possible value of an input.

- **Call:** `=GUM.SAMPLE(distribution, a, b, c, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `distribution` | number | none | Unitless integer: 0 normal, 1 rectangular, 2 triangular, 3 arcsine, 4 Student t |
| `a` | number | unit of the quantity | Finite mean or lower bound in quantity units |
| `b` | number | unit of the quantity | Finite standard deviation >= 0, upper bound > a, triangular mode in [a,c], or t scale > 0; quantity units |
| `c` | number | unit of the quantity | Triangular upper bound > a in quantity units, or finite t degrees of freedom > 0; otherwise ignored |
| `rng` | text (digits) | none | Unitless u64 seed digit text in 0..18446744073709551615. |

- **Result:** Sample in quantity units. Excel uses double precision only: there is no single-precision call.
- **Errors:** It fails when: a number is not finite, a standard deviation or scale is negative, `upper` is not greater than `lower`, the mode is outside the bounds, the degrees of freedom are not positive, or a gamma draw does not converge. `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.SAMPLE(0,10,0.5,0,"1")
  ```

  ```text
  9.98587512695
  ```
- **Method:** It uses the Box-Muller method for the normal distribution and the Marsaglia-Tsang method for the gamma draw of the Student t distribution.

### `SECOND_ORDER_STANDARD_UNCERTAINTY`

**In plain words:** Tells you how uncertain a result is when the model bends a lot. The simple method can be too small then. Use this one when the inputs are independent and follow the normal distribution.

- **Call:** `=GUM.SECOND_ORDER_STANDARD_UNCERTAINTY(model, x, u)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `model` | number | none | Unitless model integer: 0 sum, 1 product, 2 sum of squares |
| `x` | range | input unit | Nonempty finite input estimates in input units, row by row |
| `u` | range | input unit | Finite uncertainties >= 0 in input units, same length as x. |

- **Result:** Standard uncertainty in output units. Excel uses double precision only: there is no single-precision call.
- **Errors:** It fails when: an input is not finite, a list is empty or has the wrong length, a standard uncertainty is negative, or the result is not a real number. `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.SECOND_ORDER_STANDARD_UNCERTAINTY(1,{2,3},{0.1,0.2})
  ```

  ```text
  0.500399840128
  ```
- **Method:** It adds the second derivatives of the model to the first-order sum, using jets.

### `STUDENT_T_CDF`

**In plain words:** Tells you how likely it is that a Student t value is at or below a given number. Use it when you have little data.

- **Call:** `=GUM.STUDENT_T_CDF(t, nu)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `t` | number | none | Unitless t variate, not NaN; infinities allowed |
| `nu` | number | none | Finite unitless degrees of freedom > 0. |

- **Result:** Unitless probability in [0, 1]. Excel uses double precision only: there is no single-precision call.
- **Errors:** It fails when: `t` is NaN, `nu` is not finite, `nu` is zero or negative, or the calculation does not converge. `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.STUDENT_T_CDF(2,10)
  ```

  ```text
  0.963305982615
  ```
- **Method:** It uses the regularized incomplete beta function.

### `STUDENT_T_QUANTILE`

**In plain words:** Tells you which Student t value has a given share of the values below it. It is the opposite of `student_t_cdf`.

- **Call:** `=GUM.STUDENT_T_QUANTILE(p, nu)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | number | none | Finite unitless probability strictly between 0 and 1 |
| `nu` | number | none | Finite unitless degrees of freedom > 0. |

- **Result:** Unitless t variate. Excel uses double precision only: there is no single-precision call.
- **Errors:** It fails when: `p` is outside 0 to 1, `nu` is not finite or is not positive, or the calculation does not converge. `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.STUDENT_T_QUANTILE(0.975,10)
  ```

  ```text
  2.22813885199
  ```
- **Method:** It searches for the value whose cumulative probability equals `p`.

### `COVERAGE_FACTOR_TRAPEZOIDAL`

**In plain words:** Tells you the coverage factor for an input with a trapezoidal spread of values. Use it when the input is not normal.

- **Call:** `=GUM.COVERAGE_FACTOR_TRAPEZOIDAL(p, beta)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | number | none | Finite unitless probability strictly between 0 and 1 |
| `beta` | number | none | Finite unitless top-to-base ratio in [0, 1]. |

- **Result:** Unitless coverage factor. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.COVERAGE_FACTOR_TRAPEZOIDAL(0.95,0.5)
  ```

  ```text
  1.76662616131
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `COVERAGE_PROBABILITY_TRAPEZOIDAL`

**In plain words:** Tells you how likely the true value is inside a range for a trapezoidal spread. Use it when you know the coverage factor.

- **Call:** `=GUM.COVERAGE_PROBABILITY_TRAPEZOIDAL(k, beta)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `k` | number | none | Unitless nonnegative factor, not NaN; infinity allowed |
| `beta` | number | none | Finite unitless top-to-base ratio in [0, 1]. |

- **Result:** Unitless probability in [0, 1]. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.COVERAGE_PROBABILITY_TRAPEZOIDAL(2,0.5)
  ```

  ```text
  0.989878033356
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `COVERAGE_FACTOR_ARCSINE`

**In plain words:** Tells you the coverage factor for an input with an arcsine spread of values. Use it for an input that swings between two limits.

- **Call:** `=GUM.COVERAGE_FACTOR_ARCSINE(p)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | number | none | Finite unitless probability strictly between 0 and 1. |

- **Result:** Unitless coverage factor. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.COVERAGE_FACTOR_ARCSINE(0.95)
  ```

  ```text
  1.40985401393
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `COVERAGE_FACTOR`

**In plain words:** Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. Use 0.95 for the usual range of 95 in 100.

- **Call:** `=GUM.COVERAGE_FACTOR(p, nu)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | number | none | Finite unitless probability strictly between 0 and 1 |
| `nu` | number | none | Unitless degrees of freedom > 0; positive infinity allowed. |

- **Result:** Unitless coverage factor. Excel uses double precision only: there is no single-precision call.
- **Errors:** It fails when: `p` is outside 0 to 1 or is not finite, `nu` is NaN or is not positive, or the calculation does not converge. `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.COVERAGE_FACTOR(0.95,10)
  ```

  ```text
  2.22813885199
  ```
- **Method:** It takes the quantile of the Student t distribution, or of the normal distribution for infinite `nu`, for a symmetric range.

### `EXPANDED_UNCERTAINTY`

**In plain words:** Tells you the wide range around your result that holds the true value with the chance you want. It is the number that you report with a result.

- **Call:** `=GUM.EXPANDED_UNCERTAINTY(u_c, p, nu)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `u_c` | number | unit of the quantity | Finite combined standard uncertainty >= 0 in quantity units |
| `p` | number | none | Finite unitless probability strictly between 0 and 1 |
| `nu` | number | none | Unitless degrees of freedom > 0; positive infinity allowed. |

- **Result:** Expanded uncertainty in quantity units. Excel uses double precision only: there is no single-precision call.
- **Errors:** It fails when: `u_c` is negative or not finite, `p` is outside 0 to 1, or `nu` is NaN or not positive. `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.EXPANDED_UNCERTAINTY(0.5,0.95,10)
  ```

  ```text
  1.11406942599
  ```
- **Method:** It multiplies `u_c` by the coverage factor.

### `COVERAGE_PROBABILITY`

**In plain words:** Tells you how likely it is that the true value is inside a range of a given width. It is the opposite of `coverage_factor`.

- **Call:** `=GUM.COVERAGE_PROBABILITY(k, nu)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `k` | number | none | Unitless nonnegative factor, not NaN; infinity allowed |
| `nu` | number | none | Unitless degrees of freedom > 0; positive infinity allowed. |

- **Result:** Unitless probability in [0, 1]. Excel uses double precision only: there is no single-precision call.
- **Errors:** It fails when: `k` is negative or NaN, or `nu` is NaN or not positive. `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.COVERAGE_PROBABILITY(2,10)
  ```

  ```text
  0.926611965229
  ```
- **Method:** It takes the probability that a Student t value, or a normal value, lies between minus `k` and `k`.

### `COVERAGE_REGION_PROBABILITY`

**In plain words:** Tells you how likely the true values are inside a region for several results. Use it when you know the coverage factor.

- **Call:** `=GUM.COVERAGE_REGION_PROBABILITY(k, m)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `k` | number | none | Unitless nonnegative factor, not NaN; infinity allowed |
| `m` | number | none | Unitless integer output count in 1..100. |

- **Result:** Unitless probability in [0, 1]. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.COVERAGE_REGION_PROBABILITY(2,2)
  ```

  ```text
  0.864664716763
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `COVERAGE_REGION_FACTOR`

**In plain words:** Tells you the coverage factor for a region that holds several results. Use it when you know the coverage probability.

- **Call:** `=GUM.COVERAGE_REGION_FACTOR(p, m)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | number | none | Finite unitless probability strictly between 0 and 1 |
| `m` | number | none | Unitless integer output count in 1..100. |

- **Result:** Unitless coverage factor. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.COVERAGE_REGION_FACTOR(0.95,2)
  ```

  ```text
  2.44774683068
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `TYPE_A_EVALUATION`

**In plain words:** Tells you the mean, the spread and the standard uncertainty from repeated measurements. Use it for a Type A uncertainty.

- **Call:** `=GUM.TYPE_A_EVALUATION(values)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `values` | range | unit of the quantity | 2..4294967295 finite observations in quantity units, row by row. |

- **Result:** One row: mean, standard_deviation, standard_uncertainty in quantity units, then unitless degrees_of_freedom. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.TYPE_A_EVALUATION({1,2,3,4})
  ```

  ```text
  2.50000000000 1.29099444874 0.645497224368 3.00000000000
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `TYPE_A_COVARIANCE_OF_MEANS`

**In plain words:** Tells you how the means of two sets of repeated measurements are linked. Use it when two inputs come from paired readings.

- **Call:** `=GUM.TYPE_A_COVARIANCE_OF_MEANS(x, y)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | range | x unit | 2..4294967295 finite observations in x units, row by row |
| `y` | range | none | Finite paired observations in y units, same length as x. |

- **Result:** Covariance in the product of x and y units. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.TYPE_A_COVARIANCE_OF_MEANS({1,2,3,4},{2,4,5,9})
  ```

  ```text
  0.916666666667
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `TYPE_A_CORRELATION`

**In plain words:** Tells you how strongly two sets of paired readings move together, from -1 to 1. Use it to find the correlation of two inputs.

- **Call:** `=GUM.TYPE_A_CORRELATION(x, y)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | range | x unit | 2..4294967295 finite observations in x units with nonzero uncertainty |
| `y` | range | none | Finite paired observations in y units with nonzero uncertainty, same length as x. |

- **Result:** Unitless correlation in [-1, 1]. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.TYPE_A_CORRELATION({1,2,3,4},{2,4,5,9})
  ```

  ```text
  0.964763821238
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `MC_SUMMARY`

**In plain words:** Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. Use it when you ran the trials yourself.

- **Call:** `=GUM.MC_SUMMARY(values, p)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `values` | range | output unit | At least two finite values in output units, row by row; enough for p |
| `p` | number | none | Finite unitless probability strictly between 0 and 1. |

- **Result:** One row: mean, standard_uncertainty, symmetric_low, symmetric_high, shortest_low, shortest_high in output units. Excel uses double precision only: there is no single-precision call.
- **Errors:** It fails when: a value is not finite, `p` is outside 0 to 1, or the list is too short for `p`. `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.MC_SUMMARY({4.1,3.9,4.3,4.0,4.2,3.8,4.4,4.1,4.0,4.2},0.8)
  ```

  ```text
  4.10000000000 0.182574185835 3.80000000000 4.30000000000 3.80000000000 4.30000000000
  ```
- **Method:** It sorts the values, finds the mean and standard deviation, and reads the range ends from the sorted list.

### `GUM_VALIDATION`

**In plain words:** Checks if the Monte Carlo range agrees with the range from the GUM method. Use it to see if the simple method is good enough.

- **Call:** `=GUM.GUM_VALIDATION(y, u_expanded, low, high, u_mc, significant_digits)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `y` | number | output unit | Finite estimate in output units |
| `u_expanded` | number | output unit | Finite expanded uncertainty >= 0 in output units |
| `low` | number | output unit | Finite lower endpoint in output units |
| `high` | number | output unit | Finite upper endpoint >= low in output units |
| `u_mc` | number | output unit | Finite Monte Carlo standard uncertainty > 0 in output units |
| `significant_digits` | number | none | Unitless integer in 1..6. |

- **Result:** One row: d_low, d_high, delta in output units, then passed as TRUE/FALSE. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.GUM_VALIDATION(1.0,0.2,0.8,1.2,0.19,2)
  ```

  ```text
  0.00000000000 0.00000000000 0.00500000000000 TRUE
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `MC_MULTIVARIATE_SUMMARY`

**In plain words:** Tells you the estimate and the covariance of several results from Monte Carlo trials. Use it when the model gives more than one result.

- **Call:** `=GUM.MC_MULTIVARIATE_SUMMARY(values, m)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `values` | range | output unit | At least two finite trial rows of m outputs in output units, row by row |
| `m` | number | none | Unitless integer output count in 1..16777216. |

- **Result:** One row: estimate in output units, then covariance in output-unit products, row by row. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.MC_MULTIVARIATE_SUMMARY({1,2;2,3;3,5;4,4},2)
  ```

  ```text
  2.50000000000 3.50000000000 1.66666666667 1.33333333333 1.33333333333 1.66666666667
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `MC_COVERAGE_REGION_FACTOR`

**In plain words:** Finds the coverage factor for several results from Monte Carlo trials. Use it for a region, not for one range.

- **Call:** `=GUM.MC_COVERAGE_REGION_FACTOR(values, m, estimate, covariance, p)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `values` | range | output unit | Finite trial rows of m outputs in output units, row by row |
| `m` | number | none | Unitless integer output count in 1..16777216 |
| `estimate` | number | output unit | m finite estimates in output units |
| `covariance` | number | output unit squared | Finite symmetric positive definite m by m covariances in output-unit products |
| `p` | number | none | Finite unitless probability strictly between 0 and 1. |

- **Result:** Unitless coverage factor. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.MC_COVERAGE_REGION_FACTOR({1,2;2,3;3,5;4,4},2,{2.5,3.5},{1.67,1.33;1.33,1.67},0.95)
  ```

  ```text
  1.46193532756
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `MONTE_CARLO_FIXED`

**In plain words:** Finds the uncertainty of a result by trying a fixed number of random inputs. Use it when the simple method does not fit your model.

- **Call:** `=GUM.MONTE_CARLO_FIXED(model, inputs, rng, p, values)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `model` | number | none | Unitless model integer: 0 sum, 1 product, 2 sum of squares |
| `inputs` | range | none | Nonempty rows [distribution, a, b, c]: 0 normal (mean, sd >= 0), 1 rectangular (low, high > low), 2 triangular (low, mode, high), 3 arcsine (low, high), 4 t (mean, scale > 0, nu > 0); finite quantity units except unitless nu |
| `rng` | text (digits) | none | Unitless u64 seed digit text in 0..18446744073709551615 |
| `p` | number | none | Finite unitless probability strictly between 0 and 1 |
| `values` | number | none | Unitless integer trial count in 2..16777216; enough for p. |

- **Result:** One row: mean, standard_uncertainty, symmetric_low, symmetric_high, shortest_low, shortest_high in output units. Excel uses double precision only: there is no single-precision call.
- **Errors:** It fails when: `inputs` is empty, a list has the wrong length, `p` is outside 0 to 1, a distribution is not valid, the model gives a value that is not finite, or `values` is too short for `p`. `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.MONTE_CARLO_FIXED(0,{0,0,1,0;0,0,1,0},"1",0.95,1000)
  ```

  ```text
  0.0816169948108 1.45550569535 -2.80439847258 2.91114553730 -2.92603195573 2.68169098964
  ```
- **Method:** It draws each input, runs the model, and summarises all values with `mc_summary`.

### `MONTE_CARLO_FIXED_CORRELATED`

**In plain words:** Finds the uncertainty by random trials when the inputs are linked. Use it when you know the covariance of the inputs.

- **Call:** `=GUM.MONTE_CARLO_FIXED_CORRELATED(model, mean, v, rng, p, values)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `model` | number | none | Unitless model integer: 0 sum, 1 product, 2 sum of squares |
| `mean` | range | input unit | Nonempty finite input means in input units |
| `v` | range | input unit squared | Finite symmetric positive semidefinite covariance in input-unit products, row by row |
| `rng` | text (digits) | none | Unitless u64 seed digit text in 0..18446744073709551615 |
| `p` | number | none | Finite unitless probability strictly between 0 and 1 |
| `values` | number | none | Unitless integer trial count in 2..16777216; enough for p. |

- **Result:** One row: mean, standard_uncertainty, symmetric_low, symmetric_high, shortest_low, shortest_high in output units. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.MONTE_CARLO_FIXED_CORRELATED(0,{0,0},{1,0.5;0.5,1},"1",0.95,1000)
  ```

  ```text
  0.0775861435614 1.77676132659 -3.35543246669 3.66002799837 -3.58504380652 3.32570109674
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `MONTE_CARLO_ADAPTIVE`

**In plain words:** Finds the uncertainty by trying batches of random inputs until the answer is stable. Use it when you do not know how many trials you need.

- **Call:** `=GUM.MONTE_CARLO_ADAPTIVE(model, inputs, rng, p, significant_digits, values)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `model` | number | none | Unitless model integer: 0 sum, 1 product, 2 sum of squares |
| `inputs` | range | none | Nonempty rows [distribution, a, b, c]: 0 normal (mean, sd >= 0), 1 rectangular (low, high > low), 2 triangular (low, mode, high), 3 arcsine (low, high), 4 t (mean, scale > 0, nu > 0); finite quantity units except unitless nu |
| `rng` | text (digits) | none | Unitless u64 seed digit text in 0..18446744073709551615 |
| `p` | number | none | Finite unitless probability strictly between 0 and 1 |
| `significant_digits` | number | none | Unitless integer in 1..15 |
| `values` | number | none | Unitless integer capacity in 2..16777216; at least two complete batches of >= 10000. |

- **Result:** One row: mean, standard_uncertainty, symmetric_low, symmetric_high, shortest_low, shortest_high in output units. Then unitless trials, batches, and numerical_tolerance in output units. Excel uses double precision only: there is no single-precision call.
- **Errors:** It fails when: `inputs` is empty, a list has the wrong length, `p` is outside 0 to 1, `significant_digits` is outside 1 to 15, a distribution is not valid, the model gives a value that is not finite, or `values` is too short to reach the stable answer. `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.MONTE_CARLO_ADAPTIVE(0,{0,0,1,0},"1",0.95,2,20000)
  ```

  ```text
  0.00116650111601 1.00938841387 -1.95616894319 1.97418596322 -2.00166531823 1.92460097103 20000.0000000 2.00000000000 0.0500000000000
  ```
- **Method:** It adds batches of 10,000 trials and stops when the results agree to the digits you asked for.

### `EFFECTIVE_DEGREES_OF_FREEDOM`

**In plain words:** Tells you how much data supports the final uncertainty. You need it to choose the right coverage factor when some inputs come from few measurements.

- **Call:** `=GUM.EFFECTIVE_DEGREES_OF_FREEDOM(c, u, nu)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `c` | range | output unit per input unit | Nonempty finite sensitivities in output unit per input unit, row by row |
| `u` | range | input unit | Finite standard uncertainties >= 0 in input units, same length as c |
| `nu` | range | none | Unitless degrees of freedom > 0 or positive infinity, same length as c. |

- **Result:** Unitless effective degrees of freedom; positive infinity allowed. Excel uses double precision only: there is no single-precision call.
- **Errors:** It fails when: an input is not finite (except infinity in `nu`), a standard uncertainty is negative, a degrees-of-freedom value is zero or negative, a list is empty or has the wrong length, or all contributions are zero. `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.EFFECTIVE_DEGREES_OF_FREEDOM({1,1},{0.1,0.2},{5,10})
  ```

  ```text
  13.8888888889
  ```
- **Method:** It uses the Welch-Satterthwaite formula, which divides the fourth power of the combined uncertainty by the sum of each contribution to the fourth power over its degrees of freedom.

### `TYPE_B_DEGREES_OF_FREEDOM`

**In plain words:** Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. You say how sure you are of that uncertainty.

- **Call:** `=GUM.TYPE_B_DEGREES_OF_FREEDOM(relative_uncertainty)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `relative_uncertainty` | number | none | Finite unitless relative uncertainty >= 0; zero gives positive infinity. |

- **Result:** Unitless degrees of freedom. Excel uses double precision only: there is no single-precision call.
- **Errors:** It fails when: the input is not finite or is negative, or the result is too large to store. `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.TYPE_B_DEGREES_OF_FREEDOM(0.25)
  ```

  ```text
  8.00000000000
  ```
- **Method:** It divides 1 by two times the square of the relative uncertainty.

### `TYPE_B_RECTANGULAR`

**In plain words:** Tells you the standard uncertainty when a value can be anywhere between two limits with equal chance. Use it for a limit from a certificate.

- **Call:** `=GUM.TYPE_B_RECTANGULAR(half_width)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `half_width` | number | unit of the quantity | Finite half-width >= 0 in quantity units. |

- **Result:** Standard uncertainty in quantity units. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.TYPE_B_RECTANGULAR(2)
  ```

  ```text
  1.15470053838
  ```
- **Method:** It divides the half-width by the square root of 3.

### `TYPE_B_TRIANGULAR`

**In plain words:** Tells you the standard uncertainty when a value is most likely at the centre between two limits. Use it when values near the centre are more likely.

- **Call:** `=GUM.TYPE_B_TRIANGULAR(half_width)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `half_width` | number | unit of the quantity | Finite half-width >= 0 in quantity units. |

- **Result:** Standard uncertainty in quantity units. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.TYPE_B_TRIANGULAR(2)
  ```

  ```text
  0.816496580928
  ```
- **Method:** It divides the half-width by the square root of 6.

### `TYPE_B_ARCSINE`

**In plain words:** Tells you the standard uncertainty when a value swings between two limits. Use it for a value that moves like a wave.

- **Call:** `=GUM.TYPE_B_ARCSINE(half_width)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `half_width` | number | unit of the quantity | Finite half-width >= 0 in quantity units. |

- **Result:** Standard uncertainty in quantity units. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.TYPE_B_ARCSINE(2)
  ```

  ```text
  1.41421356237
  ```
- **Method:** It divides the half-width by the square root of 2.

### `TYPE_B_TRAPEZOIDAL`

**In plain words:** Tells you the standard uncertainty for a flat top with sloping sides between two limits. Use it when the limits are not sharp.

- **Call:** `=GUM.TYPE_B_TRAPEZOIDAL(half_width, beta)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `half_width` | number | unit of the quantity | Finite half-width >= 0 in quantity units |
| `beta` | number | none | Finite unitless top-to-base ratio in [0, 1]. |

- **Result:** Standard uncertainty in quantity units. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.TYPE_B_TRAPEZOIDAL(2,0.5)
  ```

  ```text
  0.912870929175
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `TYPE_B_CURVILINEAR_TRAPEZOIDAL`

**In plain words:** Tells you the standard uncertainty for a trapezoid with limits that are not exact. Use it when the limits themselves are uncertain.

- **Call:** `=GUM.TYPE_B_CURVILINEAR_TRAPEZOIDAL(half_width, d)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `half_width` | number | unit of the quantity | Finite half-width >= 0 in quantity units |
| `d` | number | unit of the quantity | Finite spread in quantity units in [0, half_width]. |

- **Result:** Standard uncertainty in quantity units. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.TYPE_B_CURVILINEAR_TRAPEZOIDAL(2,0.5)
  ```

  ```text
  1.16666666667
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `UNCERTAINTY_BUDGET`

**In plain words:** Does the whole job in one call. It finds the result, its uncertainty and the range to report. Use it when you want one answer and not each step.

- **Call:** `=GUM.UNCERTAINTY_BUDGET(model, x, u, nu, r, p)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `model` | number | none | Unitless model integer: 0 sum, 1 product, 2 sum of squares |
| `x` | range | input unit | Nonempty finite estimates in input units |
| `u` | range | input unit | Finite uncertainties >= 0 in input units, same length as x |
| `nu` | range | none | Unitless degrees of freedom > 0 or positive infinity, same length as x |
| `r` | number | none | Empty for independent inputs; otherwise symmetric n by n unitless correlations in [-1,1], diagonal 1, all nu infinite |
| `p` | number | none | Finite unitless probability strictly between 0 and 1. |

- **Result:** One row: y, combined_standard_uncertainty in output units, unitless effective_degrees_of_freedom, coverage_factor, expanded_uncertainty in output units, then c in output unit per input unit. Excel uses double precision only: there is no single-precision call.
- **Errors:** It fails when: any step below it fails, or when you give a correlation matrix and a finite degrees-of-freedom value. `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.UNCERTAINTY_BUDGET(0,{1,2},{0.1,0.2},{5,10},{},0.95)
  ```

  ```text
  3.00000000000 0.223606797750 13.8888888889 2.14639753435 0.479949079354 1.00000000000 1.00000000000
  ```
- **Method:** It runs the sensitivity, combination, degrees-of-freedom and coverage steps in this order.

### `UNCERTAINTY_CONTRIBUTIONS`

**In plain words:** Tells you how much each input adds to the combined uncertainty. Use it to see which input matters most.

- **Call:** `=GUM.UNCERTAINTY_CONTRIBUTIONS(c, u)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `c` | range | output unit per input unit | Nonempty finite sensitivities in output unit per input unit, row by row |
| `u` | range | input unit | Finite standard uncertainties >= 0 in input units, same length as c. |

- **Result:** One row: combined_standard_uncertainty in output units, then contributions in output units. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.UNCERTAINTY_CONTRIBUTIONS({3,2},{0.1,0.2})
  ```

  ```text
  0.500000000000 0.300000000000 0.400000000000
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `CONTRIBUTION_SHARES`

**In plain words:** Tells you the share of each input in the combined uncertainty, as fractions of one. Use it to rank the inputs.

- **Call:** `=GUM.CONTRIBUTION_SHARES(c, u)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `c` | range | output unit per input unit | Nonempty finite sensitivities in output unit per input unit, row by row |
| `u` | range | input unit | Finite standard uncertainties >= 0 in input units, same length as c. |

- **Result:** One row: combined_standard_uncertainty in output units, then shares as unitless variance fractions; zero total is invalid. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.CONTRIBUTION_SHARES({3,2},{0.1,0.2})
  ```

  ```text
  0.500000000000 0.360000000000 0.640000000000
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `RELATIVE_UNCERTAINTY_POWER_MODEL`

**In plain words:** Tells you the relative uncertainty of a result that is a product of powers of the inputs. Use it for formulas such as area or volume.

- **Call:** `=GUM.RELATIVE_UNCERTAINTY_POWER_MODEL(p, x, u)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | range | none | Nonempty finite unitless exponents |
| `x` | range | input unit | Finite nonzero estimates in input units, same length as p |
| `u` | range | input unit | Finite uncertainties >= 0 in input units, same length as p. |

- **Result:** Unitless relative standard uncertainty. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a loop does not converge or a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.RELATIVE_UNCERTAINTY_POWER_MODEL({1,2},{3,4},{0.1,0.2})
  ```

  ```text
  0.105409255339
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `CONFORMITY_PROBABILITY`

**In plain words:** Tells you how likely it is that the true value lies inside the tolerance.

- **Call:** `=GUM.CONFORMITY_PROBABILITY(y, u, nu, lower, upper)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `y` | number | see meaning | Measured value, finite. |
| `u` | number | see meaning | Standard uncertainty > 0, same unit as y. |
| `nu` | number | see meaning | Degrees of freedom > 0; use a large value such as 1E300 for the normal distribution. |
| `lower` | range | see meaning | One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit. |
| `upper` | range | see meaning | One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit. |

- **Result:** Probability from 0 to 1 that the true value is inside the tolerance. An empty cell in a limit is an absent limit. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.CONFORMITY_PROBABILITY(10, 0.5, 1E300, {9}, {11})
  ```

  ```text
  0.954499736104
  ```
- **Method:** It uses the normal or Student t distribution centred on the measured value.

### `NONCONFORMANCE_PROBABILITY`

**In plain words:** Tells you how likely it is that the true value lies outside the tolerance.

- **Call:** `=GUM.NONCONFORMANCE_PROBABILITY(y, u, nu, lower, upper)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `y` | number | see meaning | Measured value, finite. |
| `u` | number | see meaning | Standard uncertainty > 0, same unit as y. |
| `nu` | number | see meaning | Degrees of freedom > 0; use a large value such as 1E300 for the normal distribution. |
| `lower` | range | see meaning | One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit. |
| `upper` | range | see meaning | One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit. |

- **Result:** Probability from 0 to 1 that the true value is outside the tolerance. An empty cell in a limit is an absent limit. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.NONCONFORMANCE_PROBABILITY(10, 0.5, 1E300, {9}, {11})
  ```

  ```text
  0.0455002638963
  ```
- **Method:** It is one minus the conformity probability.

### `ACCEPTANCE_LIMITS`

**In plain words:** Gives the acceptance limits that keep the conformity probability at or above a minimum.

- **Call:** `=GUM.ACCEPTANCE_LIMITS(lower, upper, u, min_probability)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `lower` | range | see meaning | One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit. |
| `upper` | range | see meaning | One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit. |
| `u` | number | see meaning | Standard uncertainty > 0, same unit as the limits. |
| `min_probability` | number | see meaning | Minimum conformity probability, strictly between 0 and 1. |

- **Result:** One row: lower and upper acceptance limit. An empty cell in a limit is an absent limit. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.ACCEPTANCE_LIMITS({9}, {11}, 0.5, 0.95)
  ```

  ```text
  9.89810636030 10.1018936397
  ```
- **Method:** It moves each limit inward by the quantile of the distribution times the uncertainty.

### `GUARD_BAND_SIMPLE`

**In plain words:** Gives a guard band width from an expanded uncertainty and a multiplier.

- **Call:** `=GUM.GUARD_BAND_SIMPLE(expanded_uncertainty, multiplier)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `expanded_uncertainty` | number | see meaning | Expanded uncertainty >= 0. |
| `multiplier` | number | see meaning | Finite unitless multiplier. |

- **Result:** Guard band width in the unit of the uncertainty. An empty cell in a limit is an absent limit. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.GUARD_BAND_SIMPLE(1, 0.5)
  ```

  ```text
  0.500000000000
  ```
- **Method:** It multiplies the expanded uncertainty by the multiplier.

### `ACCEPTANCE_LIMITS_GUARDED`

**In plain words:** Gives the acceptance limits after the tolerance shrinks by a guard band.

- **Call:** `=GUM.ACCEPTANCE_LIMITS_GUARDED(lower, upper, w)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `lower` | range | see meaning | One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit. |
| `upper` | range | see meaning | One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit. |
| `w` | number | see meaning | Finite guard band width, same unit as the limits. |

- **Result:** One row: lower and upper acceptance limit. An empty cell in a limit is an absent limit. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.ACCEPTANCE_LIMITS_GUARDED({9}, {11}, 0.5)
  ```

  ```text
  9.50000000000 10.5000000000
  ```
- **Method:** It adds the guard band to the lower limit and subtracts it from the upper limit.

### `CONFORMITY_DECISION`

**In plain words:** Decides accept or reject for a measured value under one of three rules.

- **Call:** `=GUM.CONFORMITY_DECISION(y, u, lower, upper, rule, parameter)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `y` | number | see meaning | Measured value, finite. |
| `u` | number | see meaning | Standard uncertainty > 0, same unit as y. |
| `lower` | range | see meaning | One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit. |
| `upper` | range | see meaning | One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit. |
| `rule` | number | see meaning | Rule 0 simple acceptance, 1 guard band, 2 minimum probability. |
| `parameter` | number | see meaning | Guard band width for rule 1, minimum probability for rule 2, unused for rule 0. |

- **Result:** One row: decision (0 accept, 1 reject) and conformity probability. An empty cell in a limit is an absent limit. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.CONFORMITY_DECISION(10, 0.5, {9}, {11}, 2, 0.95)
  ```

  ```text
  0.00000000000 0.954499736104
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `MEASUREMENT_CAPABILITY_INDEX`

**In plain words:** Compares the tolerance width with the measurement uncertainty.

- **Call:** `=GUM.MEASUREMENT_CAPABILITY_INDEX(lower, upper, u)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `lower` | number | see meaning | Finite lower limit. |
| `upper` | number | see meaning | Finite upper limit above the lower limit. |
| `u` | number | see meaning | Standard uncertainty > 0. |

- **Result:** Capability index, no unit. An empty cell in a limit is an absent limit. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.MEASUREMENT_CAPABILITY_INDEX(9, 11, 0.25)
  ```

  ```text
  2.00000000000
  ```
- **Method:** It divides the tolerance width by four times the standard uncertainty.

### `TEST_UNCERTAINTY_RATIO`

**In plain words:** Compares the tolerance width with the expanded uncertainty.

- **Call:** `=GUM.TEST_UNCERTAINTY_RATIO(lower, upper, expanded_uncertainty)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `lower` | number | see meaning | Finite lower limit. |
| `upper` | number | see meaning | Finite upper limit above the lower limit. |
| `expanded_uncertainty` | number | see meaning | Expanded uncertainty > 0. |

- **Result:** Test uncertainty ratio, no unit. An empty cell in a limit is an absent limit. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.TEST_UNCERTAINTY_RATIO(9, 11, 0.5)
  ```

  ```text
  2.00000000000
  ```
- **Method:** It divides the tolerance width by twice the expanded uncertainty.

### `CONSUMER_RISK`

**In plain words:** Gives the probability that an accepted item is out of tolerance.

- **Call:** `=GUM.CONSUMER_RISK(y0, u0, lower, upper, a_lower, a_upper, u_m)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `y0` | number | see meaning | Mean of the production process, finite. |
| `u0` | number | see meaning | Standard deviation of the process > 0. |
| `lower` | range | see meaning | One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit. |
| `upper` | range | see meaning | One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit. |
| `a_lower` | range | see meaning | One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit. |
| `a_upper` | range | see meaning | One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit. |
| `u_m` | number | see meaning | Measurement standard uncertainty > 0. |

- **Result:** Probability that an accepted item is out of tolerance. An empty cell in a limit is an absent limit. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.CONSUMER_RISK(10, 0.5, {9}, {11}, {9.2}, {10.8}, 0.2)
  ```

  ```text
  0.00257508320949
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `PRODUCER_RISK`

**In plain words:** Gives the probability that a conforming item is rejected.

- **Call:** `=GUM.PRODUCER_RISK(y0, u0, lower, upper, a_lower, a_upper, u_m)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `y0` | number | see meaning | Mean of the production process, finite. |
| `u0` | number | see meaning | Standard deviation of the process > 0. |
| `lower` | range | see meaning | One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit. |
| `upper` | range | see meaning | One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit. |
| `a_lower` | range | see meaning | One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit. |
| `a_upper` | range | see meaning | One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit. |
| `u_m` | number | see meaning | Measurement standard uncertainty > 0. |

- **Result:** Probability that a conforming item is rejected. An empty cell in a limit is an absent limit. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.PRODUCER_RISK(10, 0.5, {9}, {11}, {9.2}, {10.8}, 0.2)
  ```

  ```text
  0.0944696451689
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `EN_NUMBER`

**In plain words:** Scores a laboratory value against a reference with expanded uncertainties.

- **Call:** `=GUM.EN_NUMBER(x, expanded_u_x, x_ref, expanded_u_ref)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | number | see meaning | Laboratory value, finite. |
| `expanded_u_x` | number | see meaning | Expanded uncertainty of x >= 0. |
| `x_ref` | number | see meaning | Reference value, finite. |
| `expanded_u_ref` | number | see meaning | Expanded uncertainty of the reference >= 0. |

- **Result:** En number, no unit. An empty cell in a limit is an absent limit. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.EN_NUMBER(1, 2, 0, 2)
  ```

  ```text
  0.353553390593
  ```
- **Method:** It divides the difference by the root of the sum of the squared expanded uncertainties.

### `ZETA_SCORE`

**In plain words:** Scores a laboratory value against a reference with standard uncertainties.

- **Call:** `=GUM.ZETA_SCORE(x, u_x, x_ref, u_ref)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | number | see meaning | Laboratory value, finite. |
| `u_x` | number | see meaning | Standard uncertainty of x >= 0. |
| `x_ref` | number | see meaning | Reference value, finite. |
| `u_ref` | number | see meaning | Standard uncertainty of the reference >= 0. |

- **Result:** Zeta score, no unit. An empty cell in a limit is an absent limit. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.ZETA_SCORE(1, 1, 0, 1)
  ```

  ```text
  0.707106781187
  ```
- **Method:** It divides the difference by the root of the sum of the squared standard uncertainties.

### `Z_SCORE`

**In plain words:** Scores a laboratory value against an assigned value.

- **Call:** `=GUM.Z_SCORE(x, assigned, sigma_pt)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | number | see meaning | Laboratory value, finite. |
| `assigned` | number | see meaning | Assigned value, finite. |
| `sigma_pt` | number | see meaning | Standard deviation for proficiency assessment > 0. |

- **Result:** Z score, no unit. An empty cell in a limit is an absent limit. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.Z_SCORE(10.4, 10, 0.2)
  ```

  ```text
  2.00000000000
  ```
- **Method:** It divides the difference by the proficiency standard deviation.

### `Z_PRIME_SCORE`

**In plain words:** Scores a value against an assigned value that has its own uncertainty.

- **Call:** `=GUM.Z_PRIME_SCORE(x, assigned, sigma_pt, u_assigned)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | number | see meaning | Laboratory value, finite. |
| `assigned` | number | see meaning | Assigned value, finite. |
| `sigma_pt` | number | see meaning | Standard deviation for proficiency assessment > 0. |
| `u_assigned` | number | see meaning | Standard uncertainty of the assigned value >= 0. |

- **Result:** Z prime score, no unit. An empty cell in a limit is an absent limit. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.Z_PRIME_SCORE(10.4, 10, 0.2, 0.1)
  ```

  ```text
  1.78885438200
  ```
- **Method:** It divides the difference by the root of sigma squared plus the assigned uncertainty squared.

### `SCORE_CLASS`

**In plain words:** Turns a score into a class number.

- **Call:** `=GUM.SCORE_CLASS(score, kind)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `score` | number | see meaning | Finite score. |
| `kind` | number | see meaning | Score kind: 0 En, 1 zeta, 2 z, 3 z prime. |

- **Result:** Class: 0 satisfactory, 1 questionable, 2 unsatisfactory. An empty cell in a limit is an absent limit. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:** none. This function is withdrawn: every call gives `#NUM!` with the reason "withdrawn: no clear free source, see docs/WITHDRAWN.md".
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `DEGREE_OF_EQUIVALENCE`

**In plain words:** Gives the difference between a value and a reference with its uncertainty.

- **Call:** `=GUM.DEGREE_OF_EQUIVALENCE(x, u_x, x_ref, u_ref, covariance)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | number | see meaning | Laboratory value, finite. |
| `u_x` | number | see meaning | Standard uncertainty of x >= 0. |
| `x_ref` | number | see meaning | Reference value, finite. |
| `u_ref` | number | see meaning | Standard uncertainty of the reference >= 0. |
| `covariance` | number | see meaning | Covariance of x and the reference, finite. |

- **Result:** One row: difference, its standard uncertainty and its expanded uncertainty with k = 2. An empty cell in a limit is an absent limit. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.DEGREE_OF_EQUIVALENCE(10.2, 0.1, 10, 0.1, 0)
  ```

  ```text
  0.200000000000 0.141421356237 0.282842712475
  ```
- **Method:** It subtracts the reference and combines the uncertainties with the covariance.

### `PAIRWISE_DEGREE_OF_EQUIVALENCE`

**In plain words:** Gives the difference between two laboratories with its uncertainty.

- **Call:** `=GUM.PAIRWISE_DEGREE_OF_EQUIVALENCE(x_i, u_i, x_j, u_j)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x_i` | number | see meaning | Value of laboratory i, finite. |
| `u_i` | number | see meaning | Standard uncertainty of x_i >= 0. |
| `x_j` | number | see meaning | Value of laboratory j, finite. |
| `u_j` | number | see meaning | Standard uncertainty of x_j >= 0. |

- **Result:** One row: difference, its standard uncertainty and its expanded uncertainty with k = 2. An empty cell in a limit is an absent limit. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.PAIRWISE_DEGREE_OF_EQUIVALENCE(10.2, 0.1, 10, 0.1)
  ```

  ```text
  0.200000000000 0.141421356237 0.282842712475
  ```
- **Method:** It subtracts the values and combines the uncertainties as independent.

### `DEGREE_OF_EQUIVALENCE_TO_WEIGHTED_MEAN`

**In plain words:** Gives the difference between one laboratory and the weighted mean of all.

- **Call:** `=GUM.DEGREE_OF_EQUIVALENCE_TO_WEIGHTED_MEAN(values, uncertainties, i)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `values` | range | see meaning | At least two finite values, one range. |
| `uncertainties` | range | see meaning | Standard uncertainties > 0, same length as values. |
| `i` | number | see meaning | Whole number index of the laboratory, counted from 0. |

- **Result:** One row: difference to the weighted mean, its standard uncertainty and its expanded uncertainty with k = 2. An empty cell in a limit is an absent limit. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.DEGREE_OF_EQUIVALENCE_TO_WEIGHTED_MEAN({10;10.2;9.9}, {0.1;0.1;0.2}, 0)
  ```

  ```text
  -0.0777777777778 0.0745355992500 0.149071198500
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `CONSISTENCY_CHI_SQUARE`

**In plain words:** Tests whether the values agree within their uncertainties.

- **Call:** `=GUM.CONSISTENCY_CHI_SQUARE(values, uncertainties)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `values` | range | see meaning | At least two finite values, one range. |
| `uncertainties` | range | see meaning | Standard uncertainties > 0, same length as values. |

- **Result:** One row: chi square, degrees of freedom and upper tail probability. An empty cell in a limit is an absent limit. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.CONSISTENCY_CHI_SQUARE({10;10.2;9.9}, {0.1;0.1;0.2})
  ```

  ```text
  2.88888888889 2.00000000000 0.235877082986
  ```
- **Method:** It sums the weighted squared differences from the weighted mean.

### `CONSENSUS_DERSIMONIAN_LAIRD`

**In plain words:** Gives a consensus value when the laboratories differ more than their uncertainties allow.

- **Call:** `=GUM.CONSENSUS_DERSIMONIAN_LAIRD(values, uncertainties)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `values` | range | see meaning | At least two finite values, one range. |
| `uncertainties` | range | see meaning | Standard uncertainties > 0, same length as values. |

- **Result:** One row: mean, its standard uncertainty and tau squared. An empty cell in a limit is an absent limit. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.CONSENSUS_DERSIMONIAN_LAIRD({10;10.2;9.9}, {0.1;0.1;0.2})
  ```

  ```text
  10.0696969697 0.0840874965183 0.00666666666667
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `CONSENSUS_MANDEL_PAULE`

**In plain words:** Gives a consensus value when the laboratories differ more than their uncertainties allow.

- **Call:** `=GUM.CONSENSUS_MANDEL_PAULE(values, uncertainties)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `values` | range | see meaning | At least two finite values, one range. |
| `uncertainties` | range | see meaning | Standard uncertainties > 0, same length as values. |

- **Result:** One row: mean, its standard uncertainty and tau squared. An empty cell in a limit is an absent limit. Excel uses double precision only: there is no single-precision call.
- **Errors:** `#NUM!` when an input is outside the limits in the Inputs table or no valid result exists. `#VALUE!` when a cell is not a number. Hover over the cell to read the reason, then correct the input.
- **Example:**

  ```text
  =GUM.CONSENSUS_MANDEL_PAULE({10;10.2;9.9}, {0.1;0.1;0.2})
  ```

  ```text
  10.0704666355 0.0823340302073 0.00590667290886
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

## Conformity and comparison functions

The add-in has all the functions of the conformity and comparison notes, for example `=CONFORMITY_DECISION(...)`, `=EN_NUMBER(...)`, `=CONSENSUS_DERSIMONIAN_LAIRD(values, uncertainties)` and `=CONSENSUS_MANDEL_PAULE(values, uncertainties)`.
An empty cell is an absent limit. The consensus functions take two ranges and return mean, uncertainty and tau squared in one row. An invalid input gives a `#VALUE!` error.
Plain call: En number of the value 1 with expanded uncertainty 2 and the reference 0 with expanded uncertainty 2 is 0.35355339. The tests replay the common reference files and check one invalid input (a negative uncertainty gives `invalid_input` with the argument name).

## Errors

| Error | Excel cell | Cause and fix |
|---|---|---|
| `invalid_input`, `no_value` | `#NUM!` | An input is outside its limits. Hover to read the input name and the reason. Correct the input. |
| `no_convergence` | `#VALUE!` | The run did not finish, for example the adaptive buffer is too small. Use a larger `values`. |
| Other errors, including `bad_call` | `#VALUE!` | A cell is not a number or the call is wrong. Correct the cell. |

Excel shows the code in the cell and the message on hover. `#N/A` is not used by any error today.

## Number types

- Excel uses double precision (`f64`) only. There is no single-precision call.
- Cells and ranges hold numbers. Random seeds and bits are text of decimal digits.
- Units are the units that you choose. Use the same unit for each input. Probabilities, factors and degrees of freedom have no unit.
- A scalar result fills one cell. An infinite result cannot show as a number.

## Accuracy

The test compares every result of the add-in with the result of the Rust core for the same input. The largest difference is 0 bits: the values are the same. The Rust core is compared with high-precision reference values. Excel shows fewer digits than the cell holds; the format of the cell sets the digits.

## Release notes

Newest first. Only changes that an Excel user can see.

- **Unreleased:** an Office add-in and an XLL add-in for Windows, each with every function in this page. They are in this repository and in no registry.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-gum/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-gum/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

This part is for people who maintain the add-in.

### Status

The add-in is implemented and nothing is published to AppSource or npm. The
native XLL chain follows this Office.js chain; this document covers Office.js.
See [WebAssembly](wasm.md) for the underlying module and JavaScript wrapper.


### How it works

`excel/src/functions.html` is the shared runtime page. It loads Office.js and
`register.js`; after `Office.onReady`, the registration module fetches the wasm
bytes, calls `setEngine`, installs the Excel error factory and associates all
64 IDs with their functions. The manifest selects namespace `GUM` and a
long-lived shared runtime.

`excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json`
from the function JSDoc. The checked-in metadata gives Excel its names, argument
help and result shapes. Use `functions-json --check` to check it without writing.
Do not edit the generated JSON by hand.

`excel/src/functions.ts` reshapes worksheet ranges and calls `wasm/js/gum.js`.
That wrapper invokes the Rust wasm ABI and decodes values and error details.
The Rust functions perform the mathematics through `libm`; Excel calls the same
`f64` implementation tested by the native fixture replay. No server calculation
or runtime npm dependency is needed. Office.js itself loads from the hosted URL
in the runtime page.


### Build and sideload

Owner steps (not run by the gate for sideloading or online validation):

1. Install the wasm target if needed: `rustup target add wasm32-unknown-unknown`.
   Install the host tools shown in the next section and add their `.bin` directory
   to `PATH`.
2. Build the wasm module from the repository root, then copy it to the location
   expected by the add-in builder:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-gum-wasm --target wasm32-unknown-unknown
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_gum_wasm.wasm target/wasm/
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Confirm `target/excel/dist/excel/src/ricemath_gum_wasm.wasm` exists. The builder
   reports `SKIPPED` if the module is absent; that output cannot calculate formulas.
   Serve **the `target/excel/dist` directory** over HTTPS on `localhost:3000`, with
   a locally trusted certificate and the correct wasm MIME type `application/wasm`.
4. The manifest URLs are placeholders for this local sideload setup. Check that
   `https://localhost:3000/excel/src/functions.html`,
   `https://localhost:3000/excel/src/register.js` and
   `https://localhost:3000/excel/generated/functions.json` resolve from Excel.
   Keep the built directory layout so the wrapper's relative imports resolve.
5. In an Excel host that supports custom functions and shared runtime, use
   **Insert > Add-ins > Upload My Add-in** and choose
   `target/excel/dist/excel/manifest.xml`. Enter `=GUM.NORMAL_CDF(1)` to check it.
   Upload availability depends on the host and the organization's add-in policy.
6. An online `office-addin-manifest validate target/excel/dist/excel/manifest.xml`
   is an owner check with that separate tool installed. It is not a gate step.
   The gate's local manifest check validates the repository's XML and resources;
   it does not certify host compatibility or publication readiness.

These steps do not publish the add-in. The gate only builds the distribution and
checks it locally; it neither serves HTTPS nor opens Excel.


### Lint and tests

Install host tools as an owner step, outside this repository:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select another host tool prefix. The add-in package is
private with no runtime dependencies. The gate never runs `npm install`.
An ESLint exception must be on the next line's scope and have this syntax:
`// eslint-disable-next-line <rule> -- <reason>`. No exception is needed here.

From the repository root, run `nice -n 10 tools/gate.sh`. Its Excel steps are:

- **Excel: functions.json matches the JSDoc**: `functions-json --check`.
- **Excel: tsc --strict --noEmit**: checks the runtime and test types, with Node
  types when installed. Erasable TypeScript syntax is required.
- **Excel: eslint (typescript-eslint strict) and prettier --check**: checks typed
  runtime and tests, exception comments and formatting throughout `excel/`.
- **Excel: manifest check**: `node excel/tools/addin.mjs check-manifest`.
- **Excel: custom functions under Node over the wasm module**: runs every
  `excel/tests/*.test.ts` using `node:test`, without Excel.
- **Excel: add-in build**: `node excel/tools/addin.mjs build target/excel/dist`.

Missing optional host tools print `SKIPPED`. Node and the installed wasm target
are needed for the Excel tests. After the gate builds the module and native
fixture results, run the focused checks with Node 22's type stripping:

```sh
RICEMATH_GUM_WASM="$PWD/target/wasm/ricemath_gum_wasm.wasm" RICEMATH_GUM_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
```

The replay compares native fixture results and Excel results bit for bit, including
error mappings. `excel/tests/docs.test.ts` checks every ID, the document sections,
the example source and its exact output. Its mutation check changes one output
line and verifies that the assertion names that line. No test needs an Excel host.
A successful gate ends with `GATE GREEN`.


### Example

[excel/examples/example.ts](../excel/examples/example.ts) loads the module named
by its first argument, sets the engine and prints five successful formulas from
different modules and two error cells. Values use 12 significant digits; Excel's
visible rounding depends on the cell format. The text after an error code is its
hover message. The adaptive example deliberately exhausts the trial buffer at
15 significant digits to show `#VALUE!`.

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_gum_wasm.wasm
```

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Cell value / hover message
=GUM.NORMAL_CDF(1) | 0.841344746069
=GUM.STUDENT_T_QUANTILE(0.975,10) | 2.22813885199
=GUM.COMBINED_STANDARD_UNCERTAINTY({3,4},{1,1}) | 5.00000000000
=GUM.TYPE_B_RECTANGULAR(1) | 0.577350269190
=GUM.COVERAGE_FACTOR(0.95,10) | 2.22813885199
=GUM.NORMAL_QUANTILE(-1) | #NUM!: p: must be finite and strictly between 0 and 1
=GUM.MONTE_CARLO_ADAPTIVE(0,{0,0,1,0},"1",0.95,15,20000) | #VALUE!: buffer cannot hold another complete batch
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/gum.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("Usage: example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

const cells: [string, () => number | number[][]][] = [
  ["=GUM.NORMAL_CDF(1)", (): number => f.normal_cdf(1)],
  ["=GUM.STUDENT_T_QUANTILE(0.975,10)", (): number => f.student_t_quantile(0.975, 10)],
  [
    "=GUM.COMBINED_STANDARD_UNCERTAINTY({3,4},{1,1})",
    (): number => f.combined_standard_uncertainty([[3, 4]], [[1, 1]]),
  ],
  ["=GUM.TYPE_B_RECTANGULAR(1)", (): number => f.type_b_rectangular(1)],
  ["=GUM.COVERAGE_FACTOR(0.95,10)", (): number => f.coverage_factor(0.95, 10)],
  ["=GUM.NORMAL_QUANTILE(-1)", (): number => f.normal_quantile(-1)],
  [
    '=GUM.MONTE_CARLO_ADAPTIVE(0,{0,0,1,0},"1",0.95,15,20000)',
    (): number[][] => f.monte_carlo_adaptive(0, [[0, 0, 1, 0]], "1", 0.95, 15, 20000),
  ],
];
console.log("Formula | Cell value / hover message");
for (const [formula, evaluate] of cells) {
  try {
    const value = evaluate();
    if (typeof value !== "number") throw new Error("Expected an error cell");
    console.log(`${formula} | ${value.toPrecision(12)}`);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}
```

### Layout table
The table includes every ID in `excel/generated/functions.json`. Rust function
| Excel name | Arguments: units and ranges | Rust function | Result / spill layout |
|---|---|---|---|
| `GUM.COMBINED_STANDARD_UNCERTAINTY` | `c`: Nonempty finite sensitivities, output unit per input unit, row by row; `u`: Finite standard uncertainties >= 0 in input units, same length as c. | `combined_standard_uncertainty` | Combined standard uncertainty in output units. |
| `GUM.COMBINED_STANDARD_UNCERTAINTY_CORRELATED` | `c`: Nonempty finite sensitivities, output unit per input unit, row by row; `u`: Finite standard uncertainties >= 0 in input units, same length as c; `r`: Unitless n by n symmetric correlations in [-1, 1], diagonal 1, row by row. | `combined_standard_uncertainty_correlated` | Combined standard uncertainty in output units. |
| `GUM.COMBINED_STANDARD_UNCERTAINTY_COVARIANCE` | `c`: Nonempty finite sensitivities, output unit per input unit, row by row; `v`: Finite symmetric n by n covariances in input-unit products, diagonal >= 0, row by row. | `combined_standard_uncertainty_covariance` | Combined standard uncertainty in output units. |
| `GUM.OUTPUT_COVARIANCE` | `c`: Nonempty finite m by n sensitivities in output unit per input unit, row by row; `m`: Unitless integer output count from 1 through 4294967295; `v`: Finite symmetric n by n covariances in input-unit products, diagonal >= 0, row by row. | `output_covariance` | The m by m output covariances in output-unit products, row by row as a column. |
| `GUM.OUTPUT_CORRELATION` | `u_y`: Finite symmetric m by m covariances in output-unit products, positive diagonal; `m`: Unitless integer output count in 1..4294967295. | `output_correlation` | Unitless correlations row by row as a column. |
| `GUM.SENSITIVITY_COEFFICIENTS` | `model`: Unitless model integer: 0 sum, 1 product, 2 sum of squares; `x`: Nonempty finite input estimates in input units, row by row. | `sensitivity_coefficients` | One row: value in output units, then c in output unit per input unit. |
| `GUM.MIXED_DERIVATIVES` | `model`: Unitless model integer: 0 sum, 1 product, 2 sum of squares; `x`: Nonempty finite input estimates in input units, row by row; `i`: Unitless integer input index in 0..x.length-1; `j`: Unitless integer input index in 0..x.length-1; may equal i. | `mixed_derivatives` | One row: value, d_i, d_j, d_ii, d_ij, d_jj; output units divided by differentiated input units. |
| `GUM.NORMAL_CDF` | `z`: Unitless normal variate, not NaN; infinities allowed. | `normal_cdf` | Unitless probability in [0, 1]. |
| `GUM.NORMAL_QUANTILE` | `p`: Finite unitless probability strictly between 0 and 1. | `normal_quantile` | Unitless normal variate. |
| `GUM.UNIFORM_OPEN` | `bits`: Unitless u64 digit text in 0..18446744073709551615. | `uniform_open` | Unitless value strictly between 0 and 1. |
| `GUM.SAMPLE` | `distribution`: Unitless integer: 0 normal, 1 rectangular, 2 triangular, 3 arcsine, 4 Student t; `a`: Finite mean or lower bound in quantity units; `b`: Finite standard deviation >= 0, upper bound > a, triangular mode in [a,c], or t scale > 0; quantity units; `c`: Triangular upper bound > a in quantity units, or finite t degrees of freedom > 0; otherwise ignored; `rng`: Unitless u64 seed digit text in 0..18446744073709551615. | `sample` | Sample in quantity units. |
| `GUM.SECOND_ORDER_STANDARD_UNCERTAINTY` | `model`: Unitless model integer: 0 sum, 1 product, 2 sum of squares; `x`: Nonempty finite input estimates in input units, row by row; `u`: Finite uncertainties >= 0 in input units, same length as x. | `second_order_standard_uncertainty` | Standard uncertainty in output units. |
| `GUM.STUDENT_T_CDF` | `t`: Unitless t variate, not NaN; infinities allowed; `nu`: Finite unitless degrees of freedom > 0. | `student_t_cdf` | Unitless probability in [0, 1]. |
| `GUM.STUDENT_T_QUANTILE` | `p`: Finite unitless probability strictly between 0 and 1; `nu`: Finite unitless degrees of freedom > 0. | `student_t_quantile` | Unitless t variate. |
| `GUM.COVERAGE_FACTOR_TRAPEZOIDAL` | `p`: Finite unitless probability strictly between 0 and 1; `beta`: Finite unitless top-to-base ratio in [0, 1]. | `coverage_factor_trapezoidal` | Unitless coverage factor. |
| `GUM.COVERAGE_PROBABILITY_TRAPEZOIDAL` | `k`: Unitless nonnegative factor, not NaN; infinity allowed; `beta`: Finite unitless top-to-base ratio in [0, 1]. | `coverage_probability_trapezoidal` | Unitless probability in [0, 1]. |
| `GUM.COVERAGE_FACTOR_ARCSINE` | `p`: Finite unitless probability strictly between 0 and 1. | `coverage_factor_arcsine` | Unitless coverage factor. |
| `GUM.COVERAGE_FACTOR` | `p`: Finite unitless probability strictly between 0 and 1; `nu`: Unitless degrees of freedom > 0; positive infinity allowed. | `coverage_factor` | Unitless coverage factor. |
| `GUM.EXPANDED_UNCERTAINTY` | `u_c`: Finite combined standard uncertainty >= 0 in quantity units; `p`: Finite unitless probability strictly between 0 and 1; `nu`: Unitless degrees of freedom > 0; positive infinity allowed. | `expanded_uncertainty` | Expanded uncertainty in quantity units. |
| `GUM.COVERAGE_PROBABILITY` | `k`: Unitless nonnegative factor, not NaN; infinity allowed; `nu`: Unitless degrees of freedom > 0; positive infinity allowed. | `coverage_probability` | Unitless probability in [0, 1]. |
| `GUM.COVERAGE_REGION_PROBABILITY` | `k`: Unitless nonnegative factor, not NaN; infinity allowed; `m`: Unitless integer output count in 1..100. | `coverage_region_probability` | Unitless probability in [0, 1]. |
| `GUM.COVERAGE_REGION_FACTOR` | `p`: Finite unitless probability strictly between 0 and 1; `m`: Unitless integer output count in 1..100. | `coverage_region_factor` | Unitless coverage factor. |
| `GUM.TYPE_A_EVALUATION` | `values`: 2..4294967295 finite observations in quantity units, row by row. | `type_a_evaluation` | One row: mean, standard_deviation, standard_uncertainty in quantity units, then unitless degrees_of_freedom. |
| `GUM.TYPE_A_COVARIANCE_OF_MEANS` | `x`: 2..4294967295 finite observations in x units, row by row; `y`: Finite paired observations in y units, same length as x. | `type_a_covariance_of_means` | Covariance in the product of x and y units. |
| `GUM.TYPE_A_CORRELATION` | `x`: 2..4294967295 finite observations in x units with nonzero uncertainty; `y`: Finite paired observations in y units with nonzero uncertainty, same length as x. | `type_a_correlation` | Unitless correlation in [-1, 1]. |
| `GUM.MC_SUMMARY` | `values`: At least two finite values in output units, row by row; enough for p; `p`: Finite unitless probability strictly between 0 and 1. | `mc_summary` | One row: mean, standard_uncertainty, symmetric_low, symmetric_high, shortest_low, shortest_high in output units. |
| `GUM.GUM_VALIDATION` | `y`: Finite estimate in output units; `u_expanded`: Finite expanded uncertainty >= 0 in output units; `low`: Finite lower endpoint in output units; `high`: Finite upper endpoint >= low in output units; `u_mc`: Finite Monte Carlo standard uncertainty > 0 in output units; `significant_digits`: Unitless integer in 1..6. | `gum_validation` | One row: d_low, d_high, delta in output units, then passed as TRUE/FALSE. |
| `GUM.MC_MULTIVARIATE_SUMMARY` | `values`: At least two finite trial rows of m outputs in output units, row by row; `m`: Unitless integer output count in 1..16777216. | `mc_multivariate_summary` | One row: estimate in output units, then covariance in output-unit products, row by row. |
| `GUM.MC_COVERAGE_REGION_FACTOR` | `values`: Finite trial rows of m outputs in output units, row by row; `m`: Unitless integer output count in 1..16777216; `estimate`: m finite estimates in output units; `covariance`: Finite symmetric positive definite m by m covariances in output-unit products; `p`: Finite unitless probability strictly between 0 and 1. | `mc_coverage_region_factor` | Unitless coverage factor. |
| `GUM.MONTE_CARLO_FIXED` | `model`: Unitless model integer: 0 sum, 1 product, 2 sum of squares; `inputs`: Nonempty rows [distribution, a, b, c]: 0 normal (mean, sd >= 0), 1 rectangular (low, high > low), 2 triangular (low, mode, high), 3 arcsine (low, high), 4 t (mean, scale > 0, nu > 0); finite quantity units except unitless nu; `rng`: Unitless u64 seed digit text in 0..18446744073709551615; `p`: Finite unitless probability strictly between 0 and 1; `values`: Unitless integer trial count in 2..16777216; enough for p. | `monte_carlo_fixed` | One row: mean, standard_uncertainty, symmetric_low, symmetric_high, shortest_low, shortest_high in output units. |
| `GUM.MONTE_CARLO_FIXED_CORRELATED` | `model`: Unitless model integer: 0 sum, 1 product, 2 sum of squares; `mean`: Nonempty finite input means in input units; `v`: Finite symmetric positive semidefinite covariance in input-unit products, row by row; `rng`: Unitless u64 seed digit text in 0..18446744073709551615; `p`: Finite unitless probability strictly between 0 and 1; `values`: Unitless integer trial count in 2..16777216; enough for p. | `monte_carlo_fixed_correlated` | One row: mean, standard_uncertainty, symmetric_low, symmetric_high, shortest_low, shortest_high in output units. |
| `GUM.MONTE_CARLO_ADAPTIVE` | `model`: Unitless model integer: 0 sum, 1 product, 2 sum of squares; `inputs`: Nonempty rows [distribution, a, b, c]: 0 normal (mean, sd >= 0), 1 rectangular (low, high > low), 2 triangular (low, mode, high), 3 arcsine (low, high), 4 t (mean, scale > 0, nu > 0); finite quantity units except unitless nu; `rng`: Unitless u64 seed digit text in 0..18446744073709551615; `p`: Finite unitless probability strictly between 0 and 1; `significant_digits`: Unitless integer in 1..15; `values`: Unitless integer capacity in 2..16777216; at least two complete batches of >= 10000. | `monte_carlo_adaptive` | One row: mean, standard_uncertainty, symmetric_low, symmetric_high, shortest_low, shortest_high in output units. Then unitless trials, batches, and numerical_tolerance in output units. |
| `GUM.EFFECTIVE_DEGREES_OF_FREEDOM` | `c`: Nonempty finite sensitivities in output unit per input unit, row by row; `u`: Finite standard uncertainties >= 0 in input units, same length as c; `nu`: Unitless degrees of freedom > 0 or positive infinity, same length as c. | `effective_degrees_of_freedom` | Unitless effective degrees of freedom; positive infinity allowed. |
| `GUM.TYPE_B_DEGREES_OF_FREEDOM` | `relative_uncertainty`: Finite unitless relative uncertainty >= 0; zero gives positive infinity. | `type_b_degrees_of_freedom` | Unitless degrees of freedom. |
| `GUM.TYPE_B_RECTANGULAR` | `half_width`: Finite half-width >= 0 in quantity units. | `type_b_rectangular` | Standard uncertainty in quantity units. |
| `GUM.TYPE_B_TRIANGULAR` | `half_width`: Finite half-width >= 0 in quantity units. | `type_b_triangular` | Standard uncertainty in quantity units. |
| `GUM.TYPE_B_ARCSINE` | `half_width`: Finite half-width >= 0 in quantity units. | `type_b_arcsine` | Standard uncertainty in quantity units. |
| `GUM.TYPE_B_TRAPEZOIDAL` | `half_width`: Finite half-width >= 0 in quantity units; `beta`: Finite unitless top-to-base ratio in [0, 1]. | `type_b_trapezoidal` | Standard uncertainty in quantity units. |
| `GUM.TYPE_B_CURVILINEAR_TRAPEZOIDAL` | `half_width`: Finite half-width >= 0 in quantity units; `d`: Finite spread in quantity units in [0, half_width]. | `type_b_curvilinear_trapezoidal` | Standard uncertainty in quantity units. |
| `GUM.UNCERTAINTY_BUDGET` | `model`: Unitless model integer: 0 sum, 1 product, 2 sum of squares; `x`: Nonempty finite estimates in input units; `u`: Finite uncertainties >= 0 in input units, same length as x; `nu`: Unitless degrees of freedom > 0 or positive infinity, same length as x; `r`: Empty for independent inputs; otherwise symmetric n by n unitless correlations in [-1,1], diagonal 1, all nu infinite; `p`: Finite unitless probability strictly between 0 and 1. | `uncertainty_budget` | One row: y, combined_standard_uncertainty in output units, unitless effective_degrees_of_freedom, coverage_factor, expanded_uncertainty in output units, then c in output unit per input unit. |
| `GUM.UNCERTAINTY_CONTRIBUTIONS` | `c`: Nonempty finite sensitivities in output unit per input unit, row by row; `u`: Finite standard uncertainties >= 0 in input units, same length as c. | `uncertainty_contributions` | One row: combined_standard_uncertainty in output units, then contributions in output units. |
| `GUM.CONTRIBUTION_SHARES` | `c`: Nonempty finite sensitivities in output unit per input unit, row by row; `u`: Finite standard uncertainties >= 0 in input units, same length as c. | `contribution_shares` | One row: combined_standard_uncertainty in output units, then shares as unitless variance fractions; zero total is invalid. |
| `GUM.RELATIVE_UNCERTAINTY_POWER_MODEL` | `p`: Nonempty finite unitless exponents; `x`: Finite nonzero estimates in input units, same length as p; `u`: Finite uncertainties >= 0 in input units, same length as p. | `relative_uncertainty_power_model` | Unitless relative standard uncertainty. |
| `GUM.CONFORMITY_PROBABILITY` | `y`: Measured value, finite; `u`: Standard uncertainty > 0, same unit as y; `nu`: Degrees of freedom > 0; use a large value such as 1E300 for the normal distribution; `lower`: One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit; `upper`: One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit. | `conformity_probability` | Probability from 0 to 1 that the true value is inside the tolerance. |
| `GUM.NONCONFORMANCE_PROBABILITY` | `y`: Measured value, finite; `u`: Standard uncertainty > 0, same unit as y; `nu`: Degrees of freedom > 0; use a large value such as 1E300 for the normal distribution; `lower`: One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit; `upper`: One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit. | `nonconformance_probability` | Probability from 0 to 1 that the true value is outside the tolerance. |
| `GUM.ACCEPTANCE_LIMITS` | `lower`: One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit; `upper`: One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit; `u`: Standard uncertainty > 0, same unit as the limits; `min_probability`: Minimum conformity probability, strictly between 0 and 1. | `acceptance_limits` | One row: lower and upper acceptance limit. |
| `GUM.GUARD_BAND_SIMPLE` | `expanded_uncertainty`: Expanded uncertainty >= 0; `multiplier`: Finite unitless multiplier. | `guard_band_simple` | Guard band width in the unit of the uncertainty. |
| `GUM.ACCEPTANCE_LIMITS_GUARDED` | `lower`: One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit; `upper`: One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit; `w`: Finite guard band width, same unit as the limits. | `acceptance_limits_guarded` | One row: lower and upper acceptance limit. |
| `GUM.CONFORMITY_DECISION` | `y`: Measured value, finite; `u`: Standard uncertainty > 0, same unit as y; `lower`: One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit; `upper`: One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit; `rule`: Rule 0 simple acceptance, 1 guard band, 2 minimum probability; `parameter`: Guard band width for rule 1, minimum probability for rule 2, unused for rule 0. | `conformity_decision` | One row: decision (0 accept, 1 reject) and conformity probability. |
| `GUM.MEASUREMENT_CAPABILITY_INDEX` | `lower`: Finite lower limit; `upper`: Finite upper limit above the lower limit; `u`: Standard uncertainty > 0. | `measurement_capability_index` | Capability index, no unit. |
| `GUM.TEST_UNCERTAINTY_RATIO` | `lower`: Finite lower limit; `upper`: Finite upper limit above the lower limit; `expanded_uncertainty`: Expanded uncertainty > 0. | `test_uncertainty_ratio` | Test uncertainty ratio, no unit. |
| `GUM.CONSUMER_RISK` | `y0`: Mean of the production process, finite; `u0`: Standard deviation of the process > 0; `lower`: One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit; `upper`: One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit; `a_lower`: One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit; `a_upper`: One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit; `u_m`: Measurement standard uncertainty > 0. | `consumer_risk` | Probability that an accepted item is out of tolerance. |
| `GUM.PRODUCER_RISK` | `y0`: Mean of the production process, finite; `u0`: Standard deviation of the process > 0; `lower`: One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit; `upper`: One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit; `a_lower`: One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit; `a_upper`: One cell or a 1 by 1 range in the unit of the measurand; an empty cell is an absent limit; `u_m`: Measurement standard uncertainty > 0. | `producer_risk` | Probability that a conforming item is rejected. |
| `GUM.EN_NUMBER` | `x`: Laboratory value, finite; `expanded_u_x`: Expanded uncertainty of x >= 0; `x_ref`: Reference value, finite; `expanded_u_ref`: Expanded uncertainty of the reference >= 0. | `en_number` | En number, no unit. |
| `GUM.ZETA_SCORE` | `x`: Laboratory value, finite; `u_x`: Standard uncertainty of x >= 0; `x_ref`: Reference value, finite; `u_ref`: Standard uncertainty of the reference >= 0. | `zeta_score` | Zeta score, no unit. |
| `GUM.Z_SCORE` | `x`: Laboratory value, finite; `assigned`: Assigned value, finite; `sigma_pt`: Standard deviation for proficiency assessment > 0. | `z_score` | Z score, no unit. |
| `GUM.Z_PRIME_SCORE` | `x`: Laboratory value, finite; `assigned`: Assigned value, finite; `sigma_pt`: Standard deviation for proficiency assessment > 0; `u_assigned`: Standard uncertainty of the assigned value >= 0. | `z_prime_score` | Z prime score, no unit. |
| `GUM.SCORE_CLASS` | `score`: Finite score; `kind`: Score kind: 0 En, 1 zeta, 2 z, 3 z prime. | `score_class` | Class: 0 satisfactory, 1 questionable, 2 unsatisfactory. |
| `GUM.DEGREE_OF_EQUIVALENCE` | `x`: Laboratory value, finite; `u_x`: Standard uncertainty of x >= 0; `x_ref`: Reference value, finite; `u_ref`: Standard uncertainty of the reference >= 0; `covariance`: Covariance of x and the reference, finite. | `degree_of_equivalence` | One row: difference, its standard uncertainty and its expanded uncertainty with k = 2. |
| `GUM.PAIRWISE_DEGREE_OF_EQUIVALENCE` | `x_i`: Value of laboratory i, finite; `u_i`: Standard uncertainty of x_i >= 0; `x_j`: Value of laboratory j, finite; `u_j`: Standard uncertainty of x_j >= 0. | `pairwise_degree_of_equivalence` | One row: difference, its standard uncertainty and its expanded uncertainty with k = 2. |
| `GUM.DEGREE_OF_EQUIVALENCE_TO_WEIGHTED_MEAN` | `values`: At least two finite values, one range; `uncertainties`: Standard uncertainties > 0, same length as values; `i`: Whole number index of the laboratory, counted from 0. | `degree_of_equivalence_to_weighted_mean` | One row: difference to the weighted mean, its standard uncertainty and its expanded uncertainty with k = 2. |
| `GUM.CONSISTENCY_CHI_SQUARE` | `values`: At least two finite values, one range; `uncertainties`: Standard uncertainties > 0, same length as values. | `consistency_chi_square` | One row: chi square, degrees of freedom and upper tail probability. |
| `GUM.CONSENSUS_DERSIMONIAN_LAIRD` | `values`: At least two finite values, one range; `uncertainties`: Standard uncertainties > 0, same length as values. | `consensus_dersimonian_laird` | One row: mean, its standard uncertainty and tau squared. |
| `GUM.CONSENSUS_MANDEL_PAULE` | `values`: At least two finite values, one range; `uncertainties`: Standard uncertainties > 0, same length as values. | `consensus_mandel_paule` | One row: mean, its standard uncertainty and tau squared. |
