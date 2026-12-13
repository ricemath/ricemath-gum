# pyrmathgum

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#vb)

Every measurement is a little wrong. A ruler, a scale or a sensor never gives the exact value.
`pyrmathgum` tells you how wrong a result can be.
You give it the size of the small errors in each measured value and the rule that turns them into a result.
It gives back one number: how far the result can be from the true value.
For example, you measure a box that is 2 m long and 3 m wide, and each side is wrong by about 0.1 m.
The library tells you how wrong the area of 6 square metres can be.
Laboratories, engineers and scientists use it to report results that other people can trust.

The library follows the GUM (JCGM 100), the Welch-Satterthwaite formula and the Monte Carlo method of GUM Supplement 1 (JCGM 101).
You do not need to know Rust to use it.

## Install

```sh
pip install pyrmathgum
```

Then add this line to your program:

```python
import pyrmathgum as g
```

- Python versions: 3.11 and later. One `cp311-abi3` wheel for each platform serves all these versions.
- Platforms: Linux x86_64 and aarch64 (manylinux and musllinux), macOS x86_64 and arm64, and Windows x64.
- The wheel has no runtime dependency.

The [install guide](https://github.com/ricemath/ricemath-gum/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-gum/blob/main/docs/python-wheels.md) and the [Python document](https://github.com/ricemath/ricemath-gum/blob/main/docs/python.md) give more detail, also how the package works inside.

## Quick start

This program finds the uncertainty of a result and the range to report with it.
The two inputs have the standard uncertainties 0.3 and 0.2.
Each input changes the result by 1.0 and 2.0 units for each unit of the input.

```python
import pyrmathgum as g

u_c = g.combined_standard_uncertainty([1.0, 2.0], [0.3, 0.2])
k = g.coverage_factor(0.95, 10.0)
print(f"u_c = {u_c:.6f}")
print(f"k = {k:.6f}")
print(f"U = {g.expanded_uncertainty(u_c, 0.95, 10.0):.6f}")
```

Output:

```text
u_c = 0.500000
k = 2.228139
U = 1.114069
```

- `u_c` is the combined standard uncertainty of the result.
- `k` is the coverage factor. It is the number by which you multiply `u_c`. The value 0.95 means that the range holds the true value with a chance of 95 in 100.
- `U` is the expanded uncertainty. You report it with your result.

This program shows what happens when an input is not valid. The probability 1.5 is not possible.

```python
import pyrmathgum as g

try:
    g.normal_quantile(1.5)
except g.InvalidInputError as error:
    print(type(error).__name__, error.kind_name, error.name)
```

Output:

```text
InvalidInputError invalid_input p
```

## Functions

Unsuffixed functions calculate in `float` (f64). Each function also has an `_f32` form that calculates in f32 and gives a Python `float`.
Each section below names the inputs, the result, the errors and the method of one function.

- Distributions: [`normal_cdf`](#normal_cdf), [`normal_quantile`](#normal_quantile), [`student_t_cdf`](#student_t_cdf), [`student_t_quantile`](#student_t_quantile)
- Coverage: [`coverage_factor`](#coverage_factor), [`expanded_uncertainty`](#expanded_uncertainty), [`coverage_probability`](#coverage_probability), [`coverage_factor_trapezoidal`](#coverage_factor_trapezoidal), [`coverage_probability_trapezoidal`](#coverage_probability_trapezoidal), [`coverage_factor_arcsine`](#coverage_factor_arcsine), [`coverage_region_probability`](#coverage_region_probability), [`coverage_region_factor`](#coverage_region_factor)
- Combined uncertainty: [`combined_standard_uncertainty`](#combined_standard_uncertainty), [`combined_standard_uncertainty_correlated`](#combined_standard_uncertainty_correlated), [`combined_standard_uncertainty_covariance`](#combined_standard_uncertainty_covariance), [`output_covariance`](#output_covariance), [`output_correlation`](#output_correlation)
- Sensitivities: [`sensitivity_coefficients`](#sensitivity_coefficients), [`mixed_derivatives`](#mixed_derivatives), [`second_order_standard_uncertainty`](#second_order_standard_uncertainty)
- Type A and type B: [`type_a_evaluation`](#type_a_evaluation), [`type_a_covariance_of_means`](#type_a_covariance_of_means), [`type_a_correlation`](#type_a_correlation), [`type_b_rectangular`](#type_b_rectangular), [`type_b_triangular`](#type_b_triangular), [`type_b_arcsine`](#type_b_arcsine), [`type_b_trapezoidal`](#type_b_trapezoidal), [`type_b_curvilinear_trapezoidal`](#type_b_curvilinear_trapezoidal)
- Degrees of freedom: [`type_b_degrees_of_freedom`](#type_b_degrees_of_freedom), [`effective_degrees_of_freedom`](#effective_degrees_of_freedom)
- Budgets: [`uncertainty_budget`](#uncertainty_budget), [`uncertainty_contributions`](#uncertainty_contributions), [`contribution_shares`](#contribution_shares), [`relative_uncertainty_power_model`](#relative_uncertainty_power_model)
- Random numbers and Monte Carlo: [`uniform_open`](#uniform_open), [`sample`](#sample), [`mc_summary`](#mc_summary), [`mc_multivariate_summary`](#mc_multivariate_summary), [`mc_coverage_region_factor`](#mc_coverage_region_factor), [`gum_validation`](#gum_validation), [`monte_carlo_fixed`](#monte_carlo_fixed), [`monte_carlo_fixed_correlated`](#monte_carlo_fixed_correlated), [`monte_carlo_adaptive`](#monte_carlo_adaptive)

These types are used by the functions:

- `Distribution` is a frozen `dataclass` with the fields `kind`, `a`, `b` and `c`. The numbers `a`, `b` and `c` default to 0.0. Their meaning depends on `kind`.
- `DistributionKind` is an `IntEnum` with the values `NORMAL`, `RECTANGULAR`, `TRIANGULAR`, `ARCSINE` and `STUDENT_T`.
  - `NORMAL`: `a` is the mean and `b` is the standard deviation.
  - `RECTANGULAR` and `ARCSINE`: `a` is the lower limit and `b` is the upper limit.
  - `TRIANGULAR`: `a` is the lower limit, `b` is the mode (the most likely value) and `c` is the upper limit.
  - `STUDENT_T`: `a` is the location, `b` is the scale and `c` is the degrees of freedom.
- A model for `monte_carlo_fixed`, `monte_carlo_fixed_correlated` and `monte_carlo_adaptive` is a function that takes a `list` of inputs and gives a `float`.
- A model for `sensitivity_coefficients`, `uncertainty_budget`, `mixed_derivatives` and `second_order_standard_uncertainty` takes a `list` and gives `(value, coefficients)`. The library gives it each input as a pair (value, rate of change), or as a block of 10 numbers for the two-input derivatives. The examples show both forms.
- A random source is a function with no argument. It gives a 64-bit unsigned `int`. You keep its state, so you can repeat a run.

### `normal_cdf`

**In plain words:** Tells you how likely it is that a normal value is at or below a given number. The number is counted in standard deviations from the mean.

- **Call:** `normal_cdf(z: float) -> float`
  - The form `normal_cdf_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `z` | float | standard deviations | the value | any number, also infinity; not NaN |

- **Result:** `float`, from 0 to 1: the cumulative probability.
- **Errors:** A NaN gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  print(f"{g.normal_cdf(1.96):.6f}")
  ```

  Output:

  ```text
  0.975002
  ```

- **Method:** It evaluates the normal distribution function with the error function.

### `normal_quantile`

**In plain words:** Tells you which value has a given share of the normal values below it. It is the opposite of `normal_cdf`.

- **Call:** `normal_quantile(p: float) -> float`
  - The form `normal_quantile_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | float | none | the cumulative probability | finite, greater than 0 and less than 1 |

- **Result:** `float`: the value, in standard deviations.
- **Errors:** `p` outside 0 to 1 (0 and 1 too) or not finite gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  print(f"{g.normal_quantile(0.975):.6f}")
  ```

  Output:

  ```text
  1.959964
  ```

- **Method:** It inverts the normal distribution function with a rational approximation and a refinement step.

### `student_t_cdf`

**In plain words:** Tells you how likely it is that a Student t value is at or below a given number. Use it when you have little data.

- **Call:** `student_t_cdf(t: float, nu: float) -> float`
  - The form `student_t_cdf_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `t` | float | none | the value | not NaN |
  | `nu` | float | none | the degrees of freedom | finite, greater than 0; a fraction is allowed |

- **Result:** `float`, from 0 to 1: the cumulative probability.
- **Errors:** Bad input gives `InvalidInputError`. A calculation that does not converge gives `NoConvergenceError`.
- **Example:**

  ```python
  import pyrmathgum as g

  print(f"{g.student_t_cdf(2.0, 10.0):.6f}")
  ```

  Output:

  ```text
  0.963306
  ```

- **Method:** It uses the regularized incomplete beta function.

### `student_t_quantile`

**In plain words:** Tells you which Student t value has a given share of the values below it. It is the opposite of `student_t_cdf`.

- **Call:** `student_t_quantile(p: float, nu: float) -> float`
  - The form `student_t_quantile_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | float | none | the cumulative probability | finite, greater than 0 and less than 1 |
  | `nu` | float | none | the degrees of freedom | finite, greater than 0 |

- **Result:** `float`: the t value, with no unit.
- **Errors:** Bad input gives `InvalidInputError`. A calculation that does not converge gives `NoConvergenceError`.
- **Example:**

  ```python
  import pyrmathgum as g

  print(f"{g.student_t_quantile(0.975, 10.0):.6f}")
  ```

  Output:

  ```text
  2.228139
  ```

- **Method:** It searches for the value whose cumulative probability equals `p`.

### `coverage_factor`

**In plain words:** Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. Use 0.95 for the usual range of 95 in 100.

- **Call:** `coverage_factor(p: float, nu: float) -> float`
  - The form `coverage_factor_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | float | none | the coverage probability | finite, greater than 0 and less than 1 |
  | `nu` | float | none | the degrees of freedom | greater than 0; infinity selects the normal distribution |

- **Result:** `float`: the coverage factor k, with no unit.
- **Errors:** Bad input gives `InvalidInputError`. A calculation that does not converge gives `NoConvergenceError`.
- **Example:**

  ```python
  import pyrmathgum as g

  print(f"{g.coverage_factor(0.95, 10.0):.6f}")
  ```

  Output:

  ```text
  2.228139
  ```

- **Method:** It takes the quantile of the Student t distribution, or of the normal distribution for infinite `nu`, for a symmetric range.

### `expanded_uncertainty`

**In plain words:** Tells you the wide range around your result that holds the true value with the chance you want. It is the number that you report with a result.

- **Call:** `expanded_uncertainty(u_c: float, p: float, nu: float) -> float`
  - The form `expanded_uncertainty_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u_c` | float | unit of the result | the combined standard uncertainty | finite, not negative |
  | `p` | float | none | the coverage probability | finite, greater than 0 and less than 1 |
  | `nu` | float | none | the degrees of freedom | greater than 0; infinity is allowed |

- **Result:** `float`, in the unit of the result: the expanded uncertainty.
- **Errors:** Bad input gives `InvalidInputError`. A calculation that does not converge gives `NoConvergenceError`.
- **Example:**

  ```python
  import pyrmathgum as g

  print(f"{g.expanded_uncertainty(0.5, 0.95, 10.0):.6f}")
  ```

  Output:

  ```text
  1.114069
  ```

- **Method:** It multiplies `u_c` by the coverage factor.

### `coverage_probability`

**In plain words:** Tells you how likely it is that the true value is inside a range of a given width. It is the opposite of `coverage_factor`.

- **Call:** `coverage_probability(k: float, nu: float) -> float`
  - The form `coverage_probability_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `k` | float | none | the coverage factor | not negative; infinity is allowed |
  | `nu` | float | none | the degrees of freedom | greater than 0; infinity is allowed |

- **Result:** `float`, from 0 to 1: the coverage probability.
- **Errors:** Bad input gives `InvalidInputError`. A calculation that does not converge gives `NoConvergenceError`.
- **Example:**

  ```python
  import pyrmathgum as g

  print(f"{g.coverage_probability(2.0, 10.0):.6f}")
  ```

  Output:

  ```text
  0.926612
  ```

- **Method:** It takes the probability that a Student t value, or a normal value, lies between minus `k` and `k`.

### `coverage_factor_trapezoidal`

**In plain words:** Tells you the coverage factor when the error follows a trapezoid-shaped distribution and not a normal one. You give the chance you want and the shape of the trapezoid.

- **Call:** `coverage_factor_trapezoidal(p: float, beta: float) -> float`
  - The form `coverage_factor_trapezoidal_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | float | none | the coverage probability | finite, greater than 0 and less than 1 |
  | `beta` | float | none | the shape of the trapezoid: 0 is a triangle and 1 is a rectangle | from 0 to 1 |

- **Result:** `float`: the coverage factor, with no unit.
- **Errors:** Bad input gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  print(f"{g.coverage_factor_trapezoidal(0.95, 0.5):.6f}")
  ```

  Output:

  ```text
  1.766626
  ```

- **Method:** It finds the width of the central range of the trapezoid distribution that holds the probability `p`.

### `coverage_probability_trapezoidal`

**In plain words:** Tells you how likely it is that the true value is inside a range of a given width when the error follows a trapezoid-shaped distribution. It is the opposite of `coverage_factor_trapezoidal`.

- **Call:** `coverage_probability_trapezoidal(k: float, beta: float) -> float`
  - The form `coverage_probability_trapezoidal_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `k` | float | none | the coverage factor | not negative |
  | `beta` | float | none | the shape of the trapezoid: 0 is a triangle and 1 is a rectangle | from 0 to 1 |

- **Result:** `float`, from 0 to 1: the coverage probability.
- **Errors:** Bad input gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  print(f"{g.coverage_probability_trapezoidal(1.5, 0.5):.6f}")
  ```

  Output:

  ```text
  0.867409
  ```

- **Method:** It finds the area of the trapezoid distribution between minus `k` and `k` standard deviations.

### `coverage_factor_arcsine`

**In plain words:** Tells you the coverage factor when the error follows an arcsine distribution, for example a value that swings up and down in a regular way.

- **Call:** `coverage_factor_arcsine(p: float) -> float`
  - The form `coverage_factor_arcsine_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | float | none | the coverage probability | finite, greater than 0 and less than 1 |

- **Result:** `float`: the coverage factor, with no unit.
- **Errors:** Bad input gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  print(f"{g.coverage_factor_arcsine(0.95):.6f}")
  ```

  Output:

  ```text
  1.409854
  ```

- **Method:** It finds the width of the central range of the arcsine distribution that holds the probability `p`.

### `coverage_region_probability`

**In plain words:** Tells you how likely it is that the true values of several results together are inside a region around the estimate. The region is a sphere or an ellipse in m dimensions.

- **Call:** `coverage_region_probability(k: float, m: int) -> float`
  - The form `coverage_region_probability_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `k` | float | none | the coverage factor | not negative |
  | `m` | int | none | the number of results (dimensions) | at least 1 |

- **Result:** `float`, from 0 to 1: the coverage probability.
- **Errors:** Bad input gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  print(f"{g.coverage_region_probability(2.0, 2):.6f}")
  ```

  Output:

  ```text
  0.864665
  ```

- **Method:** It uses the chi-squared distribution with `m` degrees of freedom.

### `coverage_region_factor`

**In plain words:** Tells you the coverage factor for a region that holds several results together with the chance you want. It is the opposite of `coverage_region_probability`.

- **Call:** `coverage_region_factor(p: float, m: int) -> float`
  - The form `coverage_region_factor_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | float | none | the coverage probability | finite, greater than 0 and less than 1 |
  | `m` | int | none | the number of results (dimensions) | at least 1 |

- **Result:** `float`: the coverage factor, with no unit.
- **Errors:** Bad input gives `InvalidInputError`. A calculation that does not converge gives `NoConvergenceError`.
- **Example:**

  ```python
  import pyrmathgum as g

  print(f"{g.coverage_region_factor(0.95, 2):.6f}")
  ```

  Output:

  ```text
  2.447747
  ```

- **Method:** It inverts the chi-squared distribution with `m` degrees of freedom.

### `combined_standard_uncertainty`

**In plain words:** Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. Use it when the inputs are not linked to each other.

- **Call:** `combined_standard_uncertainty(c: Sequence[float], u: Sequence[float]) -> float`
  - The form `combined_standard_uncertainty_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | sequence of float | unit of the result per unit of each input | the sensitivity coefficients | finite; at least one value |
  | `u` | sequence of float | unit of each input | the standard uncertainties | finite, not negative; as long as `c` |

- **Result:** `float`, in the unit of the result: the combined standard uncertainty.
- **Errors:** A bad value, an empty list or lists of different length give `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  print(f"{g.combined_standard_uncertainty([1.0, 2.0], [0.3, 0.2]):.6f}")
  ```

  Output:

  ```text
  0.500000
  ```

- **Method:** It adds the squares of each coefficient times its uncertainty and takes the square root.

### `combined_standard_uncertainty_correlated`

**In plain words:** Tells you how uncertain a result is when some inputs are linked to each other. You give the strength of each link as a correlation number.

- **Call:** `combined_standard_uncertainty_correlated(c: Sequence[float], u: Sequence[float], r: Sequence[float]) -> float`
  - The form `combined_standard_uncertainty_correlated_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | sequence of float | unit of the result per unit of each input | the sensitivity coefficients | finite |
  | `u` | sequence of float | unit of each input | the standard uncertainties | finite, not negative |
  | `r` | sequence of float | none | the correlation matrix, flat, row by row | n times n values, from -1 to 1, symmetric, diagonal 1 |

- **Result:** `float`, in the unit of the result: the combined standard uncertainty.
- **Errors:** A bad value, a wrong length, a matrix that is not valid or a negative variance gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  r = [1.0, 0.5, 0.5, 1.0]
  print(f"{g.combined_standard_uncertainty_correlated([1.0, 2.0], [0.3, 0.2], r):.6f}")
  ```

  Output:

  ```text
  0.608276
  ```

- **Method:** It adds the products of two coefficients, two uncertainties and their correlation for every pair of inputs, then takes the square root.

### `combined_standard_uncertainty_covariance`

**In plain words:** Tells you how uncertain a result is when you know the covariance table of the inputs. Use it when you have covariances and not correlations.

- **Call:** `combined_standard_uncertainty_covariance(c: Sequence[float], v: Sequence[float]) -> float`
  - The form `combined_standard_uncertainty_covariance_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | sequence of float | unit of the result per unit of each input | the sensitivity coefficients | finite |
  | `v` | sequence of float | product of the units of two inputs | the covariance matrix, flat, row by row | n times n values, symmetric, diagonal not negative |

- **Result:** `float`, in the unit of the result: the combined standard uncertainty.
- **Errors:** A bad value, a wrong length or a matrix that is not valid gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  v = [0.09, 0.03, 0.03, 0.04]
  print(f"{g.combined_standard_uncertainty_covariance([1.0, 2.0], v):.6f}")
  ```

  Output:

  ```text
  0.608276
  ```

- **Method:** It adds the products of two coefficients and their covariance for every pair of inputs, then takes the square root.

### `output_covariance`

**In plain words:** Tells you how several results vary together when they come from the same inputs. It gives the covariance matrix of the results.

- **Call:** `output_covariance(c: Sequence[float], m: int, v: Sequence[float], out: MutableSequence[float]) -> int`
  - The form `output_covariance_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | sequence of float | unit of each result per unit of each input | the sensitivity matrix, flat, row by row, m rows | finite |
  | `m` | int | none | the number of results | at least 1 |
  | `v` | sequence of float | product of the units of two inputs | the covariance matrix of the inputs, flat | symmetric |
  | `out` | list of float | product of the units of two results | the output list for the m times m covariance matrix | fresh `list`, m times m long |

- **Result:** `int`: 0. The function writes the matrix to `out`.
- **Errors:** Bad input gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  c = [1.0, 2.0, 0.5, 1.0]
  v = [0.09, 0.0, 0.0, 0.04]
  out = [0.0] * 4
  g.output_covariance(c, 2, v, out)
  print([round(x, 6) for x in out])
  ```

  Output:

  ```text
  [0.25, 0.125, 0.125, 0.0625]
  ```

- **Method:** It multiplies the sensitivity matrix, the input covariance matrix and the transposed sensitivity matrix.

### `output_correlation`

**In plain words:** Turns the covariance matrix of several results into a correlation matrix, which has no unit.

- **Call:** `output_correlation(u_y: Sequence[float], m: int, out: MutableSequence[float]) -> int`
  - The form `output_correlation_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u_y` | sequence of float | unit of the results | the covariance matrix of the results, flat | finite, symmetric |
  | `m` | int | none | the number of results | at least 1 |
  | `out` | list of float | none | the output list for the m times m correlation matrix | fresh `list`, m times m long |

- **Result:** `int`: 0. The function writes the matrix to `out`.
- **Errors:** Bad input gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  cov = [0.45, 0.2, 0.2, 0.17]
  out = [0.0] * 4
  g.output_correlation(cov, 2, out)
  print([round(x, 6) for x in out])
  ```

  Output:

  ```text
  [1.0, 0.723102, 0.723102, 1.0]
  ```

- **Method:** It divides each covariance by the product of the two standard deviations.

### `sensitivity_coefficients`

**In plain words:** Tells you how much the result changes when you change one input a little. It does this for every input, and it also gives you the result itself. You write the model one time and the library does the rest.

- **Call:** `sensitivity_coefficients(model: Taylor, x: Sequence[float], c: Sequence[float]) -> float`
  - The form `sensitivity_coefficients_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | callable | unit of the result | your model. It takes a list of pairs (value, rate of change) and gives `(value, [rate of change])` | see the example |
  | `x` | sequence of float | unit of each input | the input values | finite; at least one value |
  | `c` | list of float | unit of the result per unit of each input | the output list for the coefficients | fresh `list`, as long as `x` |

- **Result:** `float`, in the unit of the result: the value of the model at `x`. The function also writes the coefficients to `c`.
- **Errors:** Bad input gives `InvalidInputError`. An exception in your model is raised again after the call.
- **Example:**

  ```python
  import pyrmathgum as g

  def model(x):
      # x holds pairs: value, rate of change for each input.
      return x[0] * x[2], [x[0] * x[3] + x[1] * x[2]]


  c = [0.0, 0.0]
  value = g.sensitivity_coefficients(model, [3.0, 4.0], c)
  print(value, c)
  ```

  Output:

  ```text
  12.0 [4.0, 3.0]
  ```

- **Method:** It runs the model once for each input with dual numbers, which gives exact derivatives and needs no step size.

### `mixed_derivatives`

**In plain words:** Tells you how the result changes when you change two inputs together. You need it when the first-order sensitivities are not enough.

- **Call:** `mixed_derivatives(model: Taylor, x: Sequence[float], i: int, j: int) -> tuple[float, ...]`
  - The form `mixed_derivatives_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | callable | unit of the result | your model. It takes blocks of 10 numbers for each input and gives `(value, [9 numbers])` | see the example |
  | `x` | sequence of float | unit of each input | the input values | finite; at least one value |
  | `i` | int | none | the index of the first input | from 0 to the length of `x` minus 1 |
  | `j` | int | none | the index of the second input | from 0 to the length of `x` minus 1 |

- **Result:** `tuple` of 10 `float`: `value`, `d_i`, `d_j`, `d_ii`, `d_ij`, `d_jj`, `d_iii`, `d_iij`, `d_ijj`, `d_jjj`. Each `d_` field is a partial derivative of the model at `x`.
- **Errors:** Bad input gives `InvalidInputError`. An exception in your model is raised again after the call.
- **Example:**

  ```python
  import pyrmathgum as g

  def model(x):
      # x holds one block of 10 numbers for each input. This model is 2 * x[0].
      return 2 * x[0], [2 * v for v in x[1:10]]


  print(g.mixed_derivatives(model, [3.0, 4.0], 0, 1))
  ```

  Output:

  ```text
  (6.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
  ```

- **Method:** It runs the model with jets, which carry the derivatives through each step of the calculation.

### `second_order_standard_uncertainty`

**In plain words:** Tells you how uncertain a result is when the model bends a lot. The simple method can be too small then. Use this one when the inputs are independent and follow the normal distribution.

- **Call:** `second_order_standard_uncertainty(model: Taylor, x: Sequence[float], u: Sequence[float]) -> float`
  - The form `second_order_standard_uncertainty_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | callable | unit of the result | your model. It takes blocks of 10 numbers for each input and gives `(value, [9 numbers])` | see the example |
  | `x` | sequence of float | unit of each input | the input values | finite; at least one value |
  | `u` | sequence of float | unit of each input | the standard uncertainties | finite, not negative; as long as `x` |

- **Result:** `float`, in the unit of the result: the combined standard uncertainty with second-order terms.
- **Errors:** Bad input gives `InvalidInputError`. An exception in your model is raised again after the call.
- **Example:**

  ```python
  import pyrmathgum as g

  def model(x):
      # x holds one block of 10 numbers for each input. This model is 2 * x[0].
      return 2 * x[0], [2 * v for v in x[1:10]]


  print(f"{g.second_order_standard_uncertainty(model, [3.0, 4.0], [0.1, 0.2]):.6f}")
  ```

  Output:

  ```text
  0.200000
  ```

- **Method:** It adds the second derivatives of the model to the first-order sum, using jets.

### `type_a_evaluation`

**In plain words:** Finds the mean of repeated measurements and its uncertainty. Use it when you measured the same thing many times.

- **Call:** `type_a_evaluation(values: Sequence[float]) -> tuple[float, ...]`
  - The form `type_a_evaluation_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `values` | sequence of float | unit of the measurement | the repeated measurements | finite; at least two values |

- **Result:** `tuple` of 4 `float`: `mean`, `standard_deviation` (of one value), `standard_uncertainty` (of the mean) and `degrees_of_freedom` (the number of values minus 1).
- **Errors:** Bad input gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  print(g.type_a_evaluation([9.8, 10.1, 10.0, 9.9, 10.2]))
  ```

  Output:

  ```text
  (10.0, 0.1581138830084184, 0.07071067811865449, 4.0)
  ```

- **Method:** It finds the mean and the sample standard deviation, and divides the standard deviation by the square root of the number of values.

### `type_a_covariance_of_means`

**In plain words:** Tells you how the means of two series of paired measurements vary together.

- **Call:** `type_a_covariance_of_means(x: Sequence[float], y: Sequence[float]) -> float`
  - The form `type_a_covariance_of_means_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | sequence of float | unit of the first quantity | the first series | finite; at least two values |
  | `y` | sequence of float | unit of the second quantity | the second series | finite; as long as `x` |

- **Result:** `float`, in the product of the two units: the covariance of the two means.
- **Errors:** Bad input gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  x = [9.8, 10.1, 10.0, 9.9, 10.2]
  y = [4.9, 5.2, 5.0, 5.0, 5.2]
  print(f"{g.type_a_covariance_of_means(x, y):.6f}")
  ```

  Output:

  ```text
  0.004000
  ```

- **Method:** It divides the sample covariance of the pairs by the number of pairs.

### `type_a_correlation`

**In plain words:** Tells you how strongly two series of paired measurements are linked. The result is a number from -1 to 1.

- **Call:** `type_a_correlation(x: Sequence[float], y: Sequence[float]) -> float`
  - The form `type_a_correlation_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | sequence of float | unit of the first quantity | the first series | finite; at least two values |
  | `y` | sequence of float | unit of the second quantity | the second series | finite; as long as `x` |

- **Result:** `float`, with no unit, from -1 to 1: the correlation.
- **Errors:** Bad input gives `InvalidInputError`. A series with no spread gives an error too.
- **Example:**

  ```python
  import pyrmathgum as g

  x = [9.8, 10.1, 10.0, 9.9, 10.2]
  y = [4.9, 5.2, 5.0, 5.0, 5.2]
  print(f"{g.type_a_correlation(x, y):.6f}")
  ```

  Output:

  ```text
  0.942809
  ```

- **Method:** It divides the sample covariance by the product of the two sample standard deviations.

### `type_b_rectangular`

**In plain words:** Tells you the standard uncertainty when the true value can be anywhere inside a range with the same chance everywhere. You give the half-width of the range.

- **Call:** `type_b_rectangular(half_width: float) -> float`
  - The form `type_b_rectangular_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `half_width` | float | unit of the quantity | half of the width of the range | finite, not negative |

- **Result:** `float`, in the unit of the quantity: the standard uncertainty.
- **Errors:** Bad input gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  print(f"{g.type_b_rectangular(0.5):.6f}")
  ```

  Output:

  ```text
  0.288675
  ```

- **Method:** It divides the half-width by the square root of 3.

### `type_b_triangular`

**In plain words:** Tells you the standard uncertainty when the true value is most likely in the middle of a range and unlikely at the ends. You give the half-width of the range.

- **Call:** `type_b_triangular(half_width: float) -> float`
  - The form `type_b_triangular_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `half_width` | float | unit of the quantity | half of the width of the range | finite, not negative |

- **Result:** `float`, in the unit of the quantity: the standard uncertainty.
- **Errors:** Bad input gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  print(f"{g.type_b_triangular(0.5):.6f}")
  ```

  Output:

  ```text
  0.204124
  ```

- **Method:** It divides the half-width by the square root of 6.

### `type_b_arcsine`

**In plain words:** Tells you the standard uncertainty when the true value is most likely near the ends of a range, for example a value that swings up and down. You give the half-width of the range.

- **Call:** `type_b_arcsine(half_width: float) -> float`
  - The form `type_b_arcsine_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `half_width` | float | unit of the quantity | half of the width of the range | finite, not negative |

- **Result:** `float`, in the unit of the quantity: the standard uncertainty.
- **Errors:** Bad input gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  print(f"{g.type_b_arcsine(0.5):.6f}")
  ```

  Output:

  ```text
  0.353553
  ```

- **Method:** It divides the half-width by the square root of 2.

### `type_b_trapezoidal`

**In plain words:** Tells you the standard uncertainty when the true value lies inside a range that has a flat middle and sloping ends. You give the half-width and the shape.

- **Call:** `type_b_trapezoidal(half_width: float, beta: float) -> float`
  - The form `type_b_trapezoidal_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `half_width` | float | unit of the quantity | half of the width of the whole range | finite, not negative |
  | `beta` | float | none | the shape: 0 is a triangle and 1 is a rectangle | from 0 to 1 |

- **Result:** `float`, in the unit of the quantity: the standard uncertainty.
- **Errors:** Bad input gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  print(f"{g.type_b_trapezoidal(0.5, 0.5):.6f}")
  ```

  Output:

  ```text
  0.228218
  ```

- **Method:** It uses the formula for the standard deviation of a symmetric trapezoid distribution.

### `type_b_curvilinear_trapezoidal`

**In plain words:** Tells you the standard uncertainty for a range that has a flat middle and curved ends. Use it when the limits themselves are not exact.

- **Call:** `type_b_curvilinear_trapezoidal(half_width: float, d: float) -> float`
  - The form `type_b_curvilinear_trapezoidal_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `half_width` | float | unit of the quantity | half of the width of the whole range | finite, not negative |
  | `d` | float | unit of the quantity | the uncertainty of the limits | finite, not negative |

- **Result:** `float`, in the unit of the quantity: the standard uncertainty.
- **Errors:** Bad input gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  print(f"{g.type_b_curvilinear_trapezoidal(0.5, 0.1):.6f}")
  ```

  Output:

  ```text
  0.290593
  ```

- **Method:** It uses the formula for the standard deviation of a curvilinear trapezoid distribution.

### `type_b_degrees_of_freedom`

**In plain words:** Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. You say how sure you are of that uncertainty.

- **Call:** `type_b_degrees_of_freedom(relative_uncertainty: float) -> float`
  - The form `type_b_degrees_of_freedom_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `relative_uncertainty` | float | none | how uncertain the uncertainty itself is, as a fraction (0.25 is 25 percent) | finite, not negative |

- **Result:** `float`: the degrees of freedom. A value of 0 gives infinity.
- **Errors:** A bad value, or a result that is too large to store, gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  print(f"{g.type_b_degrees_of_freedom(0.25):.6f}")
  ```

  Output:

  ```text
  8.000000
  ```

- **Method:** It divides 1 by two times the square of the relative uncertainty.

### `effective_degrees_of_freedom`

**In plain words:** Tells you how much data supports the final uncertainty. You need it to choose the right coverage factor when some inputs come from few measurements.

- **Call:** `effective_degrees_of_freedom(c: Sequence[float], u: Sequence[float], nu: Sequence[float]) -> float`
  - The form `effective_degrees_of_freedom_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | sequence of float | unit of the result per unit of each input | the sensitivity coefficients | finite |
  | `u` | sequence of float | unit of each input | the standard uncertainties | finite, not negative |
  | `nu` | sequence of float | none | the degrees of freedom of each input | greater than 0; infinity is allowed |

- **Result:** `float`: the effective degrees of freedom. It can be infinity.
- **Errors:** A bad value, a wrong length, or all contributions zero give `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  print(f"{g.effective_degrees_of_freedom([1.0, 2.0], [0.3, 0.2], [9.0, 4.0]):.6f}")
  ```

  Output:

  ```text
  8.561644
  ```

- **Method:** It uses the Welch-Satterthwaite formula, which divides the fourth power of the combined uncertainty by the sum of each contribution to the fourth power over its degrees of freedom.

### `uncertainty_budget`

**In plain words:** Does the whole job in one call. It finds the result, its uncertainty and the range to report. Use it when you want one answer and not each step.

- **Call:** `uncertainty_budget(model: Taylor, x: Sequence[float], u: Sequence[float], nu: Sequence[float], r: Sequence[float], p: float, work: MutableSequence[float], c: MutableSequence[float]) -> tuple[float, ...]`
  - The form `uncertainty_budget_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | callable | unit of the result | your model, as for `sensitivity_coefficients` | see that function |
  | `x` | sequence of float | unit of each input | the input values | finite; at least one value |
  | `u` | sequence of float | unit of each input | the standard uncertainties | finite, not negative |
  | `nu` | sequence of float | none | the degrees of freedom of each input | greater than 0; infinity is allowed |
  | `r` | sequence of float | none | the correlation matrix, flat; give `[]` for none | if you give it, every `nu` must be infinity |
  | `p` | float | none | the coverage probability | finite, greater than 0 and less than 1 |
  | `work` | list of float | none | kept for old code; the library does not use it | give a `list` |
  | `c` | list of float | unit of the result per unit of each input | the output list for the coefficients | fresh `list`, as long as `x` |

- **Result:** `tuple` of 5 `float`: `estimate`, `combined_standard_uncertainty`, `effective_degrees_of_freedom`, `coverage_factor` and `expanded_uncertainty`. The function also writes the coefficients to `c`.
- **Errors:** Bad input gives `InvalidInputError`. An exception in your model is raised again after the call.
- **Example:**

  ```python
  import pyrmathgum as g

  def model(x):
      # x holds pairs: value, rate of change for each input.
      return x[0] * x[2], [x[0] * x[3] + x[1] * x[2]]


  c = [0.0, 0.0]
  budget = g.uncertainty_budget(model, [3.0, 4.0], [0.1, 0.2], [10.0, 10.0], [], 0.95, [0.0], c)
  print([round(v, 6) for v in budget])
  ```

  Output:

  ```text
  [12.0, 0.72111, 17.42268, 2.105923, 1.518603]
  ```

- **Method:** It runs the sensitivity, combination, degrees-of-freedom and coverage steps in this order.

### `uncertainty_contributions`

**In plain words:** Tells you how much each input adds to the combined uncertainty, in the unit of the result.

- **Call:** `uncertainty_contributions(c: Sequence[float], u: Sequence[float], out: MutableSequence[float]) -> float`
  - The form `uncertainty_contributions_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | sequence of float | unit of the result per unit of each input | the sensitivity coefficients | finite |
  | `u` | sequence of float | unit of each input | the standard uncertainties | finite, not negative |
  | `out` | list of float | unit of the result | the output list for the contributions | fresh `list`, as long as `c` |

- **Result:** `float`, in the unit of the result: the combined standard uncertainty. The function also writes each contribution to `out`.
- **Errors:** Bad input gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  out = [0.0, 0.0]
  u_c = g.uncertainty_contributions([1.0, 2.0], [0.3, 0.2], out)
  print(f"{u_c:.6f}", [round(v, 6) for v in out])
  ```

  Output:

  ```text
  0.500000 [0.3, 0.4]
  ```

- **Method:** It multiplies each coefficient by its uncertainty and finds the combined uncertainty.

### `contribution_shares`

**In plain words:** Tells you what share of the combined uncertainty each input causes. The shares add up to 1.

- **Call:** `contribution_shares(c: Sequence[float], u: Sequence[float], out: MutableSequence[float]) -> float`
  - The form `contribution_shares_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | sequence of float | unit of the result per unit of each input | the sensitivity coefficients | finite |
  | `u` | sequence of float | unit of each input | the standard uncertainties | finite, not negative |
  | `out` | list of float | none | the output list for the shares | fresh `list`, as long as `c` |

- **Result:** `float`, in the unit of the result: the combined standard uncertainty. The function also writes each share to `out`.
- **Errors:** Bad input gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  out = [0.0, 0.0]
  u_c = g.contribution_shares([1.0, 2.0], [0.3, 0.2], out)
  print(f"{u_c:.6f}", [round(v, 6) for v in out])
  ```

  Output:

  ```text
  0.500000 [0.36, 0.64]
  ```

- **Method:** It divides the square of each contribution by the sum of the squares.

### `relative_uncertainty_power_model`

**In plain words:** Tells you the relative uncertainty of a result that is a product of inputs, each raised to a power. A relative uncertainty is the uncertainty divided by the value.

- **Call:** `relative_uncertainty_power_model(p: Sequence[float], x: Sequence[float], u: Sequence[float]) -> float`
  - The form `relative_uncertainty_power_model_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | sequence of float | none | the power of each input | finite |
  | `x` | sequence of float | unit of each input | the input values | finite, not zero |
  | `u` | sequence of float | unit of each input | the standard uncertainties | finite, not negative |

- **Result:** `float`, with no unit: the relative combined standard uncertainty.
- **Errors:** Bad input gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  print(f"{g.relative_uncertainty_power_model([1.0, 2.0], [10.0, 5.0], [0.2, 0.1]):.6f}")
  ```

  Output:

  ```text
  0.044721
  ```

- **Method:** It adds the squares of each power times the relative uncertainty of its input and takes the square root.

### `uniform_open`

**In plain words:** Turns random bits into a random number between 0 and 1. The number is never exactly 0 and never exactly 1.

- **Call:** `uniform_open(bits: int) -> float`
  - The form `uniform_open_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `bits` | int | none | 64 random bits as an unsigned integer | from 0 to 2**64 - 1 |

- **Result:** `float`, strictly between 0 and 1.
- **Errors:** It does not fail for a valid integer.
- **Example:**

  ```python
  import pyrmathgum as g

  print(g.uniform_open(1 << 63))
  ```

  Output:

  ```text
  0.5000000000000001
  ```

- **Method:** It uses the top bits of the integer and adds one half, so that the value is exact.

### `sample`

**In plain words:** Draws one random value from a distribution that you describe. Use it to try one possible value of an input.

- **Call:** `sample(distribution: Distribution, rng: Callable[[], int]) -> float`
  - The form `sample_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `distribution` | `Distribution` | unit of the quantity | the distribution; see the numbers for each kind below | valid for its kind |
  | `rng` | callable | none | your random source: no argument, gives a 64-bit unsigned integer | none |

- **Result:** `float`, in the unit of the quantity: one random value.
- **Errors:** A bad distribution gives `InvalidInputError`. A gamma draw that does not converge gives `NoConvergenceError`.
- **Example:**

  ```python
  import random
  import pyrmathgum as g

  r = random.Random(1)


  def rng() -> int:
      return r.getrandbits(64)

  d = g.Distribution(g.DistributionKind.NORMAL, 10.0, 0.2)
  print(f"{g.sample(d, rng):.6f}")
  ```

  Output:

  ```text
  10.068479
  ```

- **Method:** It uses the Box-Muller method for the normal distribution and the Marsaglia-Tsang method for the gamma draw of the Student t distribution.

### `mc_summary`

**In plain words:** Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. Use it when you ran the trials yourself.

- **Call:** `mc_summary(values: MutableSequence[float], p: float) -> tuple[float, ...]`
  - The form `mc_summary_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `values` | list of float | unit of the result | the model values of all trials | finite; the function sorts the `list` in place |
  | `p` | float | none | the coverage probability | finite, greater than 0 and less than 1 |

- **Result:** `tuple` of 6 `float`: `mean`, `standard_uncertainty`, `symmetric_low`, `symmetric_high`, `shortest_low`, `shortest_high`.
- **Errors:** Bad input, or a list that is too short for `p`, gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  values = [float(v) for v in range(1, 1001)]
  print([round(v, 3) for v in g.mc_summary(values, 0.95)])
  ```

  Output:

  ```text
  [500.5, 288.819, 25.0, 975.0, 1.0, 951.0]
  ```

- **Method:** It sorts the values, finds the mean and standard deviation, and reads the range ends from the sorted list.

### `mc_multivariate_summary`

**In plain words:** Turns the trials of a model with several results into a mean and a covariance matrix for the results.

- **Call:** `mc_multivariate_summary(values: Sequence[float], m: int, estimate: MutableSequence[float], covariance: MutableSequence[float]) -> int`
  - The form `mc_multivariate_summary_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `values` | sequence of float | unit of the results | the trials, flat, with m results in each trial | finite |
  | `m` | int | none | the number of results | at least 1 |
  | `estimate` | list of float | unit of the results | the output list for the mean of each result | fresh `list`, m long |
  | `covariance` | list of float | product of the units | the output list for the covariance matrix | fresh `list`, m times m long |

- **Result:** `int`: 0. The function writes `estimate` and `covariance`.
- **Errors:** Bad input gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  values = [1.0, 2.0, 2.0, 3.0, 3.0, 5.0, 4.0, 4.0]
  est, cov = [0.0] * 2, [0.0] * 4
  g.mc_multivariate_summary(values, 2, est, cov)
  print(est, [round(v, 6) for v in cov])
  ```

  Output:

  ```text
  [2.5, 3.5] [1.666667, 1.333333, 1.333333, 1.666667]
  ```

- **Method:** It finds the mean of each result and the sample covariance of each pair.

### `mc_coverage_region_factor`

**In plain words:** Tells you the coverage factor of a region for several results, found from Monte Carlo trials.

- **Call:** `mc_coverage_region_factor(values: Sequence[float], m: int, estimate: Sequence[float], covariance: Sequence[float], p: float, work: MutableSequence[float]) -> float`
  - The form `mc_coverage_region_factor_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `values` | sequence of float | unit of the results | the trials, flat, with m results in each trial | finite |
  | `m` | int | none | the number of results | at least 1 |
  | `estimate` | sequence of float | unit of the results | the mean of each result | finite |
  | `covariance` | sequence of float | product of the units | the covariance matrix, flat | symmetric |
  | `p` | float | none | the coverage probability | finite, greater than 0 and less than 1 |
  | `work` | list of float | none | a work list | fresh `list`, at least m times m plus the number of trials |

- **Result:** `float`: the coverage factor, with no unit.
- **Errors:** Bad input gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  values = [1.0, 2.0, 2.0, 3.0, 3.0, 5.0, 4.0, 4.0, 2.5, 3.5, 3.5, 4.5]
  est, cov = [0.0] * 2, [0.0] * 4
  g.mc_multivariate_summary(values, 2, est, cov)
  work = [0.0] * (4 + 6)
  print(f"{g.mc_coverage_region_factor(values, 2, est, cov, 0.9, work):.6f}")
  ```

  Output:

  ```text
  1.775117
  ```

- **Method:** It finds the distance of each trial from the mean and reads the distance that holds the share `p`.

### `gum_validation`

**In plain words:** Checks if the first-order method agrees with the Monte Carlo method. It compares the two ranges.

- **Call:** `gum_validation(y: float, u_expanded: float, low: float, high: float, u_mc: float, significant_digits: int) -> tuple[float, ...]`
  - The form `gum_validation_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `y` | float | unit of the result | the result of the first-order method | finite |
  | `u_expanded` | float | unit of the result | its expanded uncertainty | finite, not negative |
  | `low` | float | unit of the result | the low end of the Monte Carlo range | finite |
  | `high` | float | unit of the result | the high end of the Monte Carlo range | finite, not less than `low` |
  | `u_mc` | float | unit of the result | the standard uncertainty from Monte Carlo | finite, greater than 0 |
  | `significant_digits` | int | none | how many digits count | from 1 to 15 |

- **Result:** `tuple` of 4 `float`: `d_low`, `d_high` (the differences of the range ends), `delta` (the numerical tolerance) and `passed` (1.0 when both differences are not more than `delta`, else 0.0).
- **Errors:** Bad input gives `InvalidInputError`.
- **Example:**

  ```python
  import pyrmathgum as g

  print([round(v, 6) for v in g.gum_validation(20.0, 1.1, 18.9, 21.1, 0.55, 2)])
  ```

  Output:

  ```text
  [0.0, 0.0, 0.005, 1.0]
  ```

- **Method:** It compares the range ends of the two methods with a tolerance from the stated number of significant digits.

### `monte_carlo_fixed`

**In plain words:** Finds the uncertainty of a result by trying a fixed number of random inputs. Use it when the simple method does not fit your model.

- **Call:** `monte_carlo_fixed(model: Callable[[list[float]], float], inputs: Sequence[Distribution], rng: Callable[[], int], p: float, x: MutableSequence[float], values: MutableSequence[float]) -> tuple[float, ...]`
  - The form `monte_carlo_fixed_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | callable | unit of the result | your model: it takes a `list` of inputs and gives a `float` | finite result |
  | `inputs` | sequence of `Distribution` | unit of each input | one distribution for each input; the inputs are independent | at least one |
  | `rng` | callable | none | your random source | none |
  | `p` | float | none | the coverage probability | finite, greater than 0 and less than 1 |
  | `x` | list of float | unit of each input | a work list | fresh `list`, as long as `inputs` |
  | `values` | list of float | unit of the result | a list for the model values; its length is the number of trials | fresh `list`, long enough for `p` |

- **Result:** `tuple` of 6 `float`: `mean`, `standard_uncertainty`, `symmetric_low`, `symmetric_high`, `shortest_low`, `shortest_high`.
- **Errors:** Bad input gives `InvalidInputError`. An exception in your model is raised again after the call.
- **Example:**

  ```python
  import random
  import pyrmathgum as g

  r = random.Random(1)


  def rng() -> int:
      return r.getrandbits(64)


  def model(x):
      return x[0] * x[1]


  inputs = [
      g.Distribution(g.DistributionKind.NORMAL, 10.0, 0.2),
      g.Distribution(g.DistributionKind.RECTANGULAR, 1.0, 3.0),
  ]
  summary = g.monte_carlo_fixed(model, inputs, rng, 0.95, [0.0] * 2, [0.0] * 20000)
  print([round(v, 2) for v in summary])
  ```

  Output:

  ```text
  [19.95, 5.82, 10.48, 29.59, 10.2, 29.26]
  ```

- **Method:** It draws each input, runs the model, and summarises all values with `mc_summary`.

### `monte_carlo_fixed_correlated`

**In plain words:** Finds the uncertainty by trying random inputs that are linked to each other. You give the mean and the covariance matrix of the inputs, and they follow the normal distribution.

- **Call:** `monte_carlo_fixed_correlated(model: Callable[[list[float]], float], mean: Sequence[float], v: Sequence[float], rng: Callable[[], int], p: float, work: MutableSequence[float], values: MutableSequence[float]) -> tuple[float, ...]`
  - The form `monte_carlo_fixed_correlated_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | callable | unit of the result | your model: it takes a `list` of inputs and gives a `float` | finite result |
  | `mean` | sequence of float | unit of each input | the mean of each input | finite; at least one |
  | `v` | sequence of float | product of the units | the covariance matrix, flat | symmetric, valid covariance matrix |
  | `rng` | callable | none | your random source | none |
  | `p` | float | none | the coverage probability | finite, greater than 0 and less than 1 |
  | `work` | list of float | none | a work list | fresh `list`, at least n times n plus 2 n long for n inputs |
  | `values` | list of float | unit of the result | a list for the model values; its length is the number of trials | fresh `list`, long enough for `p` |

- **Result:** `tuple` of 6 `float`: `mean`, `standard_uncertainty`, `symmetric_low`, `symmetric_high`, `shortest_low`, `shortest_high`.
- **Errors:** Bad input gives `InvalidInputError`. An exception in your model is raised again after the call.
- **Example:**

  ```python
  import random
  import pyrmathgum as g

  r = random.Random(1)


  def rng() -> int:
      return r.getrandbits(64)


  def model(x):
      return x[0] * x[1]


  v = [0.04, 0.01, 0.01, 0.09]
  summary = g.monte_carlo_fixed_correlated(model, [10.0, 2.0], v, rng, 0.95, [0.0] * 8, [0.0] * 20000)
  print([round(x, 2) for x in summary])
  ```

  Output:

  ```text
  [20.02, 3.09, 14.05, 26.14, 13.99, 26.07]
  ```

- **Method:** It draws normal inputs with the given covariance, runs the model and summarises the values with `mc_summary`.

### `monte_carlo_adaptive`

**In plain words:** Finds the uncertainty by trying batches of random inputs until the answer is stable. Use it when you do not know how many trials you need.

- **Call:** `monte_carlo_adaptive(model: Callable[[list[float]], float], inputs: Sequence[Distribution], rng: Callable[[], int], p: float, significant_digits: int, x: MutableSequence[float], values: MutableSequence[float]) -> tuple[float, ...]`
  - The form `monte_carlo_adaptive_f32` has the same call. It calculates in f32 and gives a Python `float`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | callable | unit of the result | your model: it takes a `list` of inputs and gives a `float` | finite result |
  | `inputs` | sequence of `Distribution` | unit of each input | one distribution for each input | at least one |
  | `rng` | callable | none | your random source | none |
  | `p` | float | none | the coverage probability | finite, greater than 0 and less than 1 |
  | `significant_digits` | int | none | how many digits must be stable | from 1 to 15 |
  | `x` | list of float | unit of each input | a work list | fresh `list`, as long as `inputs` |
  | `values` | list of float | unit of the result | a list for the model values; its length is the most trials | fresh `list` |

- **Result:** `tuple` of 9 numbers: the 6 summary values of `mc_summary`, then `trials`, `batches` and `tolerance`.
- **Errors:** Bad input gives `InvalidInputError`. A `values` list that is too short to reach a stable answer gives `NoConvergenceError`.
- **Example:**

  ```python
  import random
  import pyrmathgum as g

  r = random.Random(1)


  def rng() -> int:
      return r.getrandbits(64)


  def model(x):
      return x[0] * x[1]


  inputs = [
      g.Distribution(g.DistributionKind.NORMAL, 10.0, 0.2),
      g.Distribution(g.DistributionKind.RECTANGULAR, 1.0, 3.0),
  ]
  result = g.monte_carlo_adaptive(model, inputs, rng, 0.95, 1, [0.0] * 2, [0.0] * 200000)
  print([round(v, 2) for v in result[:6]], int(result[6]), int(result[7]))
  ```

  Output:

  ```text
  [19.95, 5.82, 10.48, 29.59, 10.2, 29.26] 20000 2
  ```

- **Method:** It adds batches of 10,000 trials and stops when the results agree to the digits you asked for.

## Errors

A call that fails raises an exception. It does not return a status.
Catch `GumError` to catch every failure of the library. Each exception also has a Python built-in base class:

- `GumError`: the base class of all failures from the library.
- `InvalidInputError`: an argument is not valid. It is also a `ValueError`. Correct the argument.
- `NoValueError`: no result can be shown as a number. It is also an `ArithmeticError`.
- `NoConvergenceError`: an iteration or work-list limit is reached. It is also an `ArithmeticError`. Give a longer list or other inputs.
- `NullPointerError`: a required value is missing. It is also a `ValueError`.
- `PanicError`: the library stopped on an internal fault. It is also an `ArithmeticError`.
- `UnknownError`: an unknown failure. It is also an `ArithmeticError`.
- `LibraryNotFoundError`: the library file is missing when you import the package. It is an `OSError`. Install the package again.

Each `GumError` has these attributes:

- `kind_name`: the kind of the failure, for example `invalid_input`.
- `name`: the name of the input that caused it, for example `p`.
- `reason`: a short text for a person.
- `position`: the position of the argument in the call, from 0, or `None`.
- `status` and `kind`: the numbers behind `kind_name`.
- `expected`, `found`, `index`, `expected_value` and `found_value`: more detail. They are `None` when they are not set.

```python
import pyrmathgum as g

try:
    g.coverage_factor(0.95, -1.0)
except g.GumError as error:
    print(type(error).__name__, error.kind_name, error.name)
    print(isinstance(error, ValueError))
```

Output:

```text
InvalidInputError invalid_input nu
True
```

## Number types

- Functions without a suffix use `float` (f64, 64-bit floating point).
- Functions with the `_f32` suffix change numeric inputs to f32 (32-bit). They give their results as Python `float` values.
- A function that writes to a list needs a fresh mutable `list` for each such argument. `mc_summary` sorts its `values` list in place.
- A result with many numbers is a `tuple` of `float`. The Result line of each function names the fields in order.

## Accuracy

The Python package calls the same Rust code as the Rust crate, so it gives the same results, bit for bit.
A test compares every reference result of the library with the result of the package, also the f32 results widened to f64.
The [validation report](https://github.com/ricemath/ricemath-gum/blob/main/docs/validation-report.json) lists what was compared: 1,718 reference rows for `f64` and 1,701 for `f32`, with 96 rows for each type that check the errors.
Each row gives the largest error that it allows. The Monte Carlo functions are random, so their results are compared with statistical bounds.

## Release notes

Newest first. Only changes that a Python user can see are here.

### Python 0.1.1 (2026-12-11)

First release of `pyrmathgum` on PyPI.

- Python bindings over the library, for each function in `f64` and `f32`.
- The same results as the Rust crate, bit for bit.
- Safe to call from many threads.
- A checked example in the [Python document](https://github.com/ricemath/ricemath-gum/blob/main/docs/python.md).

The full list of changes for all languages is in the [CHANGELOG](https://github.com/ricemath/ricemath-gum/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-gum/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
