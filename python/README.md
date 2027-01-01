# pyrmathgum

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-gum/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-gum/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-gum/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-gum/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-gum/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-gum/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-gum/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-gum/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-gum/blob/main/vb/README.md)

`pyrmathgum` is the Python package of the `ricemath-gum` library. It calculates measurement uncertainty.

Every measurement is a little wrong. A ruler, a scale or a sensor never gives the exact value.
This library tells you how wrong a result can be.
You give it the size of the small errors in each measured value and the rule that turns them into a result.
It gives back one number: how far the result can be from the true value.
For example, you measure a box that is 2 m long and 3 m wide, and each side is wrong by about 0.1 m.
The library tells you how wrong the area of 6 square metres can be.
Laboratories, engineers and scientists use it to report results that other people can trust.

The package is for engineers and scientists who write Python and make uncertainty budgets. It gives combined standard uncertainty, effective degrees of freedom, coverage factors, expanded uncertainty and Monte Carlo summaries. It follows the GUM (JCGM 100), the Welch-Satterthwaite formula and the Monte Carlo method of GUM Supplement 1 (JCGM 101). You do not need to know Rust.

## Install

```sh
pip install pyrmathgum
```

- Python versions: 3.11 and later. One `cp311-abi3` wheel for each platform serves all these versions.
- Platforms: Linux x86_64 and aarch64 (manylinux and musllinux), macOS x86_64 and arm64, and Windows x64.
- The wheel has no runtime dependency.
- Other packages:

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (Python 3.11 and later) | abi3 wheels | On PyPI |
| Every other platform with Rust (for example FreeBSD, riscv64 or ppc64le) | source package | Not on PyPI yet |
| Free-threaded Python 3.14t (Linux, macOS, Windows) | wheel for 3.14t | Built by the workflow, not on PyPI yet |

- Import line:

```python
import pyrmathgum as g
```

More help: the [install guide](https://github.com/ricemath/ricemath-gum/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-gum/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-gum/blob/main/docs/python-notes.md).

## Quick start

This program gets a result. It computes the combined standard uncertainty of two inputs, the coverage factor and the expanded uncertainty:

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

This program shows an error. A probability must be greater than 0 and less than 1:

```python
import pyrmathgum as g

try:
    g.normal_quantile(1.5)
except g.InvalidInputError as error:
    print("Bad input:", error.name, "-", error.reason)
```

Output:

```text
Bad input: p - must be finite and strictly between 0 and 1
```

## Functions

Each function has an `_f32` form with the same arguments. The `_f32` form calculates in f32 and gives a Python `float`. A function without the suffix uses f64.

- **Combine uncertainties:** [`combined_standard_uncertainty`](#combined_standard_uncertainty), [`combined_standard_uncertainty_correlated`](#combined_standard_uncertainty_correlated), [`combined_standard_uncertainty_covariance`](#combined_standard_uncertainty_covariance), [`output_covariance`](#output_covariance), [`output_correlation`](#output_correlation)
- **Find sensitivities:** [`sensitivity_coefficients`](#sensitivity_coefficients), [`mixed_derivatives`](#mixed_derivatives), [`second_order_standard_uncertainty`](#second_order_standard_uncertainty)
- **Type A and Type B evaluation:** [`type_a_evaluation`](#type_a_evaluation), [`type_a_covariance_of_means`](#type_a_covariance_of_means), [`type_a_correlation`](#type_a_correlation), [`type_b_rectangular`](#type_b_rectangular), [`type_b_triangular`](#type_b_triangular), [`type_b_arcsine`](#type_b_arcsine), [`type_b_trapezoidal`](#type_b_trapezoidal), [`type_b_curvilinear_trapezoidal`](#type_b_curvilinear_trapezoidal)
- **Degrees of freedom:** [`effective_degrees_of_freedom`](#effective_degrees_of_freedom), [`type_b_degrees_of_freedom`](#type_b_degrees_of_freedom)
- **Normal and Student t distributions:** [`normal_cdf`](#normal_cdf), [`normal_quantile`](#normal_quantile), [`student_t_cdf`](#student_t_cdf), [`student_t_quantile`](#student_t_quantile)
- **Coverage:** [`coverage_factor`](#coverage_factor), [`expanded_uncertainty`](#expanded_uncertainty), [`coverage_probability`](#coverage_probability), [`coverage_factor_trapezoidal`](#coverage_factor_trapezoidal), [`coverage_probability_trapezoidal`](#coverage_probability_trapezoidal), [`coverage_factor_arcsine`](#coverage_factor_arcsine), [`coverage_region_probability`](#coverage_region_probability), [`coverage_region_factor`](#coverage_region_factor)
- **Budgets:** [`uncertainty_budget`](#uncertainty_budget), [`uncertainty_contributions`](#uncertainty_contributions), [`contribution_shares`](#contribution_shares), [`relative_uncertainty_power_model`](#relative_uncertainty_power_model)
- **Random numbers and Monte Carlo:** [`uniform_open`](#uniform_open), [`sample`](#sample), [`mc_summary`](#mc_summary), [`mc_multivariate_summary`](#mc_multivariate_summary), [`mc_coverage_region_factor`](#mc_coverage_region_factor), [`monte_carlo_fixed`](#monte_carlo_fixed), [`monte_carlo_fixed_correlated`](#monte_carlo_fixed_correlated), [`monte_carlo_adaptive`](#monte_carlo_adaptive), [`gum_validation`](#gum_validation)
- **Conformity and laboratory comparison:** [`conformity_probability`](#conformity_probability), [`nonconformance_probability`](#nonconformance_probability), [`acceptance_limits`](#acceptance_limits), [`guard_band_simple`](#guard_band_simple), [`acceptance_limits_guarded`](#acceptance_limits_guarded), [`decision`](#decision), [`measurement_capability_index`](#measurement_capability_index), [`test_uncertainty_ratio`](#test_uncertainty_ratio), [`consumer_risk`](#consumer_risk), [`producer_risk`](#producer_risk), [`en_number`](#en_number), [`zeta_score`](#zeta_score), [`z_score`](#z_score), [`z_prime_score`](#z_prime_score), [`score_class`](#score_class), [`degree_of_equivalence`](#degree_of_equivalence), [`pairwise_degree_of_equivalence`](#pairwise_degree_of_equivalence), [`degree_of_equivalence_to_weighted_mean`](#degree_of_equivalence_to_weighted_mean), [`consistency_chi_square`](#consistency_chi_square), [`consensus_dersimonian_laird`](#consensus_dersimonian_laird), [`consensus_mandel_paule`](#consensus_mandel_paule)
- **Types:** `Distribution` and `DistributionKind` are described in [Number types](#number-types).


### `combined_standard_uncertainty`

**In plain words:** Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. Use it when the inputs are not linked to each other.

- **Call:** `combined_standard_uncertainty(c: Sequence[float], u: Sequence[float]) -> float`. The form `combined_standard_uncertainty_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | `Sequence[float]` | result unit per input unit | The sensitivity coefficient of each input. | Not empty. Each value is finite. |
  | `u` | `Sequence[float]` | unit of each input | The standard uncertainty of each input. | Each value is finite and not negative. Same length as the other lists. |

- **Result:** `float`, unit of the result. The combined standard uncertainty.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite (NaN or infinity), a standard uncertainty is negative, a list is empty, or the lists have different lengths. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathgum as g

u_c = g.combined_standard_uncertainty([1.0, 2.0], [0.3, 0.2])
print(f"{u_c:.6f}")
```

Output:

```text
0.500000
```

- **Method:** It adds the squares of each coefficient times its uncertainty and takes the square root.

### `combined_standard_uncertainty_correlated`

**In plain words:** Tells you how uncertain a result is when some inputs are linked to each other. You give the strength of each link as a correlation number.

- **Call:** `combined_standard_uncertainty_correlated(c: Sequence[float], u: Sequence[float], r: Sequence[float]) -> float`. The form `combined_standard_uncertainty_correlated_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | `Sequence[float]` | result unit per input unit | The sensitivity coefficient of each input. | Not empty. Each value is finite. |
  | `u` | `Sequence[float]` | unit of each input | The standard uncertainty of each input. | Each value is finite and not negative. Same length as the other lists. |
  | `r` | `Sequence[float]` | none | The correlation matrix of the inputs, row by row (n times n values). | Finite, symmetric, each value from -1 to 1, ones on the diagonal. |

- **Result:** `float`, unit of the result. The combined standard uncertainty.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is not 1, a value is outside -1 to 1, or the matrix gives a negative variance. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathgum as g

u_c = g.combined_standard_uncertainty_correlated([1.0, 2.0], [0.3, 0.2], [1.0, 0.5, 0.5, 1.0])
print(f"{u_c:.6f}")
```

Output:

```text
0.608276
```

- **Method:** It adds the products of two coefficients, two uncertainties and their correlation for every pair of inputs, then takes the square root.

### `combined_standard_uncertainty_covariance`

**In plain words:** Tells you how uncertain a result is when you know the covariance table of the inputs. Use it when you have covariances and not correlations.

- **Call:** `combined_standard_uncertainty_covariance(c: Sequence[float], v: Sequence[float]) -> float`. The form `combined_standard_uncertainty_covariance_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | `Sequence[float]` | result unit per input unit | The sensitivity coefficient of each input. | Not empty. Each value is finite. |
  | `v` | `Sequence[float]` | unit of input squared | The covariance matrix of the inputs, row by row (n times n values). | Finite, symmetric, not negative on the diagonal. |

- **Result:** `float`, unit of the result. The combined standard uncertainty.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is negative, or the matrix gives a negative variance. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathgum as g

u_c = g.combined_standard_uncertainty_covariance([1.0, 2.0], [0.09, 0.03, 0.03, 0.04])
print(f"{u_c:.6f}")
```

Output:

```text
0.608276
```

- **Method:** It adds the products of two coefficients and their covariance for every pair of inputs, then takes the square root.

### `output_covariance`

**In plain words:** Gives the covariance matrix of several results when you know how each result depends on each input and how the inputs vary together.

- **Call:** `output_covariance(c: Sequence[float], m: int, v: Sequence[float], out: MutableSequence[float]) -> int`. The form `output_covariance_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | `Sequence[float]` | result unit per input unit | The sensitivity matrix, row by row (m rows, n columns). | Finite, not empty. |
  | `m` | `int` | none | The number of results (rows of `c`). | Greater than 0. |
  | `v` | `Sequence[float]` | unit of input squared | The covariance matrix of the inputs, row by row (n times n values). | Finite, symmetric, not negative on the diagonal. |
  | `out` | `MutableSequence[float]` | unit of result squared | A fresh `list` of zeros of length m times m. The function writes the covariance matrix here. | Length m times m. |

- **Result:** `int`, a status. It is 0. The result is in `out`.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `m` is 0, a list has the wrong length, a value is not finite, or `v` is not symmetric. Correct the argument that `error.name` names.
  - `NoValueError` (also a `ArithmeticError`): A variance is negative or the result overflows. Check the covariance matrix `v`.

- **Example:**

```python
import pyrmathgum as g

out = [0.0] * 4
g.output_covariance([1.0, 2.0, 3.0, 4.0], 2, [0.09, 0.0, 0.0, 0.04], out)
print([round(v, 6) for v in out])
```

Output:

```text
[0.25, 0.59, 0.59, 1.45]
```

- **Method:** It computes U_y = C U_x C^T.

### `output_correlation`

**In plain words:** Turns a covariance matrix of several results into a correlation matrix, with numbers from -1 to 1.

- **Call:** `output_correlation(u_y: Sequence[float], m: int, out: MutableSequence[float]) -> int`. The form `output_correlation_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u_y` | `Sequence[float]` | unit of result squared | The covariance matrix of the results, row by row (m times m values). | Finite, symmetric, positive on the diagonal. |
  | `m` | `int` | none | The number of results. | Greater than 0. |
  | `out` | `MutableSequence[float]` | none | A fresh `list` of zeros of length m times m. The function writes the correlation matrix here. | Length m times m. |

- **Result:** `int`, a status. It is 0. The result is in `out`.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `m` is 0, a list has the wrong length, or a value is not finite. Correct the argument that `error.name` names.
  - `NoValueError` (also a `ArithmeticError`): A diagonal value is not positive. Check the covariance matrix `u_y`.

- **Example:**

```python
import pyrmathgum as g

out = [0.0] * 4
g.output_correlation([0.25, 0.1, 0.1, 0.16], 2, out)
print([round(v, 6) for v in out])
```

Output:

```text
[1.0, 0.5, 0.5, 1.0]
```

- **Method:** It computes r_ij = u_ij / (sqrt(u_ii) times sqrt(u_jj)).


### `sensitivity_coefficients`

**In plain words:** Tells you how much the result changes when you change one input a little. It does this for every input, and it also gives you the result itself. You write the model one time and the library does the rest.

- **Call:** `sensitivity_coefficients(model: Taylor, x: Sequence[float], c: Sequence[float]) -> float`. The form `sensitivity_coefficients_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | `Taylor` | none | A dual-number model (see Number types). It gets pairs `(value, derivative)` and returns `(value, [derivative])`. | Must return finite values. |
  | `x` | `Sequence[float]` | unit of each input | The input values. | Not empty. Each value is finite. |
  | `c` | `Sequence[float]` | result unit per input unit | A fresh `list` of zeros as long as `x`. The function writes the coefficients here. | Same length as `x`. |

- **Result:** `float`, unit of the result. The model value at `x`. The function also fills `c`.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite, `x` is empty, a buffer has the wrong length, or the model gives a value that is not finite. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathgum as g


def product(x):
    # x holds (value, derivative) pairs; return the value and its derivative.
    return x[0] * x[2], [x[0] * x[3] + x[1] * x[2]]


c = [0.0, 0.0]
value = g.sensitivity_coefficients(product, [2.0, 3.0], c)
print(value, c)
```

Output:

```text
6.0 [3.0, 2.0]
```

- **Method:** It runs the model once for each input with dual numbers, which gives exact derivatives and needs no step size.

### `mixed_derivatives`

**In plain words:** Tells you how the result changes when you change two inputs together. You need it when the first-order sensitivities are not enough.

- **Call:** `mixed_derivatives(model: Taylor, x: Sequence[float], i: int, j: int) -> tuple[float, ...]`. The form `mixed_derivatives_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | `Taylor` | none | A jet model (see Number types). It gets blocks of 10 coefficients and returns `(value, [9 coefficients])`. | Must return finite values. |
  | `x` | `Sequence[float]` | unit of each input | The input values. | Not empty. Each value is finite. |
  | `i` | `int` | none | The index of the first input. | From 0 to `len(x) - 1`. |
  | `j` | `int` | none | The index of the second input. | From 0 to `len(x) - 1`. It can equal `i`. |

- **Result:** `tuple` of 10 `float`: `value`, `d_i`, `d_j`, `d_ii`, `d_ij`, `d_jj`, `d_iii`, `d_iij`, `d_ijj`, `d_jjj`. These are the model value and its partial derivatives, in the unit of the result per input unit to the power of the order.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite, `x` is empty, `i` or `j` is not less than the length of `x`, the work list has the wrong length, or the model gives a value that is not finite. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathgum as g

POWERS = [(0, 0), (1, 0), (0, 1), (2, 0), (1, 1), (0, 2), (3, 0), (2, 1), (1, 2), (0, 3)]


def product(x):
    # x holds blocks of 10 Taylor coefficients; multiply block 0 by block 1.
    a, b = x[:10], x[10:20]
    out = [0.0] * 10
    for i, (p, q) in enumerate(POWERS):
        for j, (r, s) in enumerate(POWERS):
            if (p + r, q + s) in POWERS:
                out[POWERS.index((p + r, q + s))] += a[i] * b[j]
    return out[0], out[1:]


result = g.mixed_derivatives(product, [2.0, 3.0], 0, 1)
print(result)
```

Output:

```text
(6.0, 3.0, 2.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0)
```

- **Method:** It runs the model with jets, which carry the derivatives through each step of the calculation.

### `second_order_standard_uncertainty`

**In plain words:** Tells you how uncertain a result is when the model bends a lot. The simple method can be too small then. Use this one when the inputs are independent and follow the normal distribution.

- **Call:** `second_order_standard_uncertainty(model: Taylor, x: Sequence[float], u: Sequence[float]) -> float`. The form `second_order_standard_uncertainty_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | `Taylor` | none | A jet model (see Number types). It gets blocks of 10 coefficients and returns `(value, [9 coefficients])`. | Must return finite values. |
  | `x` | `Sequence[float]` | unit of each input | The input values. | Not empty. Each value is finite. |
  | `u` | `Sequence[float]` | unit of each input | The standard uncertainty of each input. | Each value is finite and not negative. Same length as the other lists. |

- **Result:** `float`, unit of the result. The combined standard uncertainty with second-order terms.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite, a list is empty or has the wrong length, a standard uncertainty is negative, or the result is not a real number. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathgum as g

POWERS = [(0, 0), (1, 0), (0, 1), (2, 0), (1, 1), (0, 2), (3, 0), (2, 1), (1, 2), (0, 3)]


def product(x):
    # x holds blocks of 10 Taylor coefficients; multiply block 0 by block 1.
    a, b = x[:10], x[10:20]
    out = [0.0] * 10
    for i, (p, q) in enumerate(POWERS):
        for j, (r, s) in enumerate(POWERS):
            if (p + r, q + s) in POWERS:
                out[POWERS.index((p + r, q + s))] += a[i] * b[j]
    return out[0], out[1:]


u_c = g.second_order_standard_uncertainty(product, [2.0, 3.0], [0.1, 0.2])
print(f"{u_c:.6f}")
```

Output:

```text
0.500400
```

- **Method:** It adds the second derivatives of the model to the first-order sum, using jets.


### `type_a_evaluation`

**In plain words:** Takes repeated readings of one quantity and gives their mean, their spread and the uncertainty of the mean. Use it when you measured the same thing many times.

- **Call:** `type_a_evaluation(values: Sequence[float]) -> tuple[float, ...]`. The form `type_a_evaluation_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `values` | `Sequence[float]` | unit of the quantity | The repeated readings. | At least 2 values. Each value is finite. |

- **Result:** `tuple` of 4 `float`: the mean, the sample standard deviation, the standard uncertainty of the mean (all in the unit of the quantity) and the degrees of freedom (no unit).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): There are fewer than 2 values, or a value is not finite. Give at least 2 finite readings.

- **Example:**

```python
import pyrmathgum as g

values = [10.1, 10.3, 9.9, 10.2, 10.0]
print([round(v, 6) for v in g.type_a_evaluation(values)])
```

Output:

```text
[10.1, 0.158114, 0.070711, 4.0]
```

- **Method:** It computes the mean, the sample standard deviation s, the uncertainty u = s / sqrt(n) and the degrees of freedom n - 1.

### `type_a_covariance_of_means`

**In plain words:** Tells you how much the means of two series of paired readings change together. Use it when two quantities were read at the same time.

- **Call:** `type_a_covariance_of_means(x: Sequence[float], y: Sequence[float]) -> float`. The form `type_a_covariance_of_means_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `Sequence[float]` | unit of x | The readings of the first quantity. | At least 2 values, finite. |
  | `y` | `Sequence[float]` | unit of y | The readings of the second quantity. | Same length as `x`, finite. |

- **Result:** `float`, unit of x times unit of y. The covariance of the two means.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): A list is too short, the lists have different lengths, or a value is not finite. Give two finite lists of the same length, at least 2 values each.

- **Example:**

```python
import pyrmathgum as g

x = [1.0, 2.0, 3.0, 4.0]
y = [2.1, 3.9, 6.2, 7.8]
print(f"{g.type_a_covariance_of_means(x, y):.6f}")
```

Output:

```text
0.808333
```

- **Method:** It sums the products of the differences from each mean and divides by n(n - 1).

### `type_a_correlation`

**In plain words:** Tells you how strongly two series of paired readings move together, as a number from -1 to 1.

- **Call:** `type_a_correlation(x: Sequence[float], y: Sequence[float]) -> float`. The form `type_a_correlation_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `Sequence[float]` | unit of x | The readings of the first quantity. | At least 2 values, finite. |
  | `y` | `Sequence[float]` | unit of y | The readings of the second quantity. | Same length as `x`, finite. |

- **Result:** `float`, no unit, from -1 to 1. The correlation of the two means.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): A list is too short, the lists have different lengths, or a value is not finite. Give two finite lists of the same length.
  - `NoValueError` (also a `ArithmeticError`): One series is constant, so its uncertainty is zero. Use readings that are not all equal.

- **Example:**

```python
import pyrmathgum as g

x = [1.0, 2.0, 3.0, 4.0]
y = [2.1, 3.9, 6.2, 7.8]
print(f"{g.type_a_correlation(x, y):.6f}")
```

Output:

```text
0.997828
```

- **Method:** It divides the covariance of the means by the product of the two standard uncertainties.

### `type_b_rectangular`

**In plain words:** Gives the standard uncertainty when the value can be anywhere in an interval with the same chance. Use it for limits with no other knowledge.

- **Call:** `type_b_rectangular(half_width: float) -> float`. The form `type_b_rectangular_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `half_width` | `float` | unit of the quantity | Half of the width of the interval that holds the value (the limit `a`). | Finite and not negative. |

- **Result:** `float`, unit of the quantity. The standard uncertainty.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `half_width` is negative or not finite. Give a finite half-width of 0 or more.

- **Example:**

```python
import pyrmathgum as g

print(f"{g.type_b_rectangular(0.5):.6f}")
```

Output:

```text
0.288675
```

- **Method:** It divides the half-width a by sqrt(3).

### `type_b_triangular`

**In plain words:** Gives the standard uncertainty when the value is most likely at the middle of the interval and less likely near the ends.

- **Call:** `type_b_triangular(half_width: float) -> float`. The form `type_b_triangular_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `half_width` | `float` | unit of the quantity | Half of the width of the interval that holds the value (the limit `a`). | Finite and not negative. |

- **Result:** `float`, unit of the quantity. The standard uncertainty.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `half_width` is negative or not finite. Give a finite half-width of 0 or more.

- **Example:**

```python
import pyrmathgum as g

print(f"{g.type_b_triangular(0.5):.6f}")
```

Output:

```text
0.204124
```

- **Method:** It divides the half-width a by sqrt(6).

### `type_b_arcsine`

**In plain words:** Gives the standard uncertainty when the value is most likely near the two ends of the interval, for example a sine wave.

- **Call:** `type_b_arcsine(half_width: float) -> float`. The form `type_b_arcsine_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `half_width` | `float` | unit of the quantity | Half of the width of the interval that holds the value (the limit `a`). | Finite and not negative. |

- **Result:** `float`, unit of the quantity. The standard uncertainty.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `half_width` is negative or not finite. Give a finite half-width of 0 or more.

- **Example:**

```python
import pyrmathgum as g

print(f"{g.type_b_arcsine(0.5):.6f}")
```

Output:

```text
0.353553
```

- **Method:** It divides the half-width a by sqrt(2).

### `type_b_trapezoidal`

**In plain words:** Gives the standard uncertainty when the value has a trapezoid shape between two limits: it is equally likely in the middle and less likely near the ends.

- **Call:** `type_b_trapezoidal(half_width: float, beta: float) -> float`. The form `type_b_trapezoidal_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `half_width` | `float` | unit of the quantity | Half of the width of the interval that holds the value (the limit `a`). | Finite and not negative. |
  | `beta` | `float` | none | The shape of the trapezoid. 0 is a triangle and 1 is a rectangle. | Finite, from 0 to 1. |

- **Result:** `float`, unit of the quantity. The standard uncertainty.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `half_width` is negative or not finite, or `beta` is not from 0 to 1. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathgum as g

print(f"{g.type_b_trapezoidal(0.5, 0.5):.6f}")
```

Output:

```text
0.228218
```

- **Method:** It computes a times sqrt((1 + beta squared) / 6), where a is the half-width.

### `type_b_curvilinear_trapezoidal`

**In plain words:** Gives the standard uncertainty when the limits are not exactly known: each limit can move by an amount d.

- **Call:** `type_b_curvilinear_trapezoidal(half_width: float, d: float) -> float`. The form `type_b_curvilinear_trapezoidal_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `half_width` | `float` | unit of the quantity | Half of the width of the interval that holds the value (the limit `a`). | Finite and not negative. |
  | `d` | `float` | unit of the quantity | How far each limit can move. | Finite, from 0 to `half_width`. |

- **Result:** `float`, unit of the quantity. The standard uncertainty.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `half_width` is negative or not finite, or `d` is not from 0 to `half_width`. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathgum as g

print(f"{g.type_b_curvilinear_trapezoidal(0.5, 0.1):.6f}")
```

Output:

```text
0.290593
```

- **Method:** It computes a times sqrt(1/3 + (d/a) squared / 9), where a is the half-width.


### `effective_degrees_of_freedom`

**In plain words:** Tells you how much data supports the final uncertainty. You need it to choose the right coverage factor when some inputs come from few measurements.

- **Call:** `effective_degrees_of_freedom(c: Sequence[float], u: Sequence[float], nu: Sequence[float]) -> float`. The form `effective_degrees_of_freedom_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | `Sequence[float]` | result unit per input unit | The sensitivity coefficient of each input. | Not empty. Each value is finite. |
  | `u` | `Sequence[float]` | unit of each input | The standard uncertainty of each input. | Each value is finite and not negative. Same length as the other lists. |
  | `nu` | `Sequence[float]` | none | The degrees of freedom of each input. | Each value is greater than 0. Infinity is allowed. |

- **Result:** `float`, no unit. The effective degrees of freedom. It can be infinity.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite (except infinity in `nu`), a standard uncertainty is negative, a degrees-of-freedom value is zero or negative, a list is empty or has the wrong length, or all contributions are zero. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathgum as g

nu_eff = g.effective_degrees_of_freedom([1.0, 2.0], [0.3, 0.2], [9.0, 4.0])
print(f"{nu_eff:.6f}")
```

Output:

```text
8.561644
```

- **Method:** It uses the Welch-Satterthwaite formula, which divides the fourth power of the combined uncertainty by the sum of each contribution to the fourth power over its degrees of freedom.

### `type_b_degrees_of_freedom`

**In plain words:** Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. You say how sure you are of that uncertainty.

- **Call:** `type_b_degrees_of_freedom(relative_uncertainty: float) -> float`. The form `type_b_degrees_of_freedom_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `relative_uncertainty` | `float` | none | How uncertain the uncertainty itself is, as a fraction. 0.25 means 25 percent. | Finite and not negative. |

- **Result:** `float`, no unit. The degrees of freedom. 0 gives infinity.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): The input is not finite or is negative, or the result is too large to store. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathgum as g

print(g.type_b_degrees_of_freedom(0.25))
```

Output:

```text
8.0
```

- **Method:** It divides 1 by two times the square of the relative uncertainty.


### `normal_cdf`

**In plain words:** Tells you how likely it is that a normal value is at or below a given number. The number is counted in standard deviations from the mean.

- **Call:** `normal_cdf(z: float) -> float`. The form `normal_cdf_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `z` | `float` | standard deviations | The value to look up. | Not NaN. Infinity is allowed. |

- **Result:** `float`, no unit. The cumulative probability, from 0 to 1.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `z` is NaN. Correct the argument that `error.name` names.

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

- **Call:** `normal_quantile(p: float) -> float`. The form `normal_quantile_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `float` | none | The cumulative probability. | Finite, greater than 0 and less than 1. |

- **Result:** `float`, standard deviations. The value `z` with `normal_cdf(z) == p`.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `p` is not finite, or is 0 or 1 or outside that range. Correct the argument that `error.name` names.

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

- **Call:** `student_t_cdf(t: float, nu: float) -> float`. The form `student_t_cdf_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `t` | `float` | none | The t value. | Not NaN. |
  | `nu` | `float` | none | The degrees of freedom. | Finite and greater than 0. It can be a fraction. |

- **Result:** `float`, no unit. The cumulative probability, from 0 to 1.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `t` is NaN, `nu` is not finite, `nu` is zero or negative, or the calculation does not converge. Correct the argument that `error.name` names.
  - `NoConvergenceError` (also an `ArithmeticError`): the calculation does not converge. Check that the arguments are not extreme.

- **Example:**

```python
import pyrmathgum as g

print(f"{g.student_t_cdf(2.228139, 10.0):.6f}")
```

Output:

```text
0.975000
```

- **Method:** It uses the regularized incomplete beta function.

### `student_t_quantile`

**In plain words:** Tells you which Student t value has a given share of the values below it. It is the opposite of `student_t_cdf`.

- **Call:** `student_t_quantile(p: float, nu: float) -> float`. The form `student_t_quantile_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `float` | none | The cumulative probability. | Finite, greater than 0 and less than 1. |
  | `nu` | `float` | none | The degrees of freedom. | Finite and greater than 0. |

- **Result:** `float`, no unit. The t value.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `p` is outside 0 to 1, `nu` is not finite or is not positive, or the calculation does not converge. Correct the argument that `error.name` names.
  - `NoConvergenceError` (also an `ArithmeticError`): the calculation does not converge. Check that the arguments are not extreme.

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

- **Call:** `coverage_factor(p: float, nu: float) -> float`. The form `coverage_factor_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `float` | none | The coverage probability. | Finite, greater than 0 and less than 1. |
  | `nu` | `float` | none | The degrees of freedom. | Greater than 0. Infinity is allowed. |

- **Result:** `float`, no unit. The coverage factor k.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `p` is outside 0 to 1 or is not finite, `nu` is NaN or is not positive, or the calculation does not converge. Correct the argument that `error.name` names.
  - `NoConvergenceError` (also an `ArithmeticError`): the calculation does not converge. Check that the arguments are not extreme.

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

- **Call:** `expanded_uncertainty(u_c: float, p: float, nu: float) -> float`. The form `expanded_uncertainty_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u_c` | `float` | unit of the result | The combined standard uncertainty. | Finite and not negative. |
  | `p` | `float` | none | The coverage probability. | Finite, greater than 0 and less than 1. |
  | `nu` | `float` | none | The degrees of freedom. | Greater than 0. Infinity is allowed. |

- **Result:** `float`, unit of the result. The expanded uncertainty.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `u_c` is negative or not finite, `p` is outside 0 to 1, or `nu` is NaN or not positive. Correct the argument that `error.name` names.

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

- **Call:** `coverage_probability(k: float, nu: float) -> float`. The form `coverage_probability_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `k` | `float` | none | The coverage factor. | Not negative. Infinity is allowed. |
  | `nu` | `float` | none | The degrees of freedom. | Greater than 0. Infinity is allowed. |

- **Result:** `float`, from 0 to 1. The coverage probability. A `k` of infinity gives 1.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `k` is negative or NaN, or `nu` is NaN or not positive. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathgum as g

print(f"{g.coverage_probability(2.228139, 10.0):.6f}")
```

Output:

```text
0.950000
```

- **Method:** It takes the probability that a Student t value, or a normal value, lies between minus `k` and `k`.

### `coverage_factor_trapezoidal`

**In plain words:** Gives the coverage factor for a trapezoid-shaped result, for a chosen coverage probability.

- **Call:** `coverage_factor_trapezoidal(p: float, beta: float) -> float`. The form `coverage_factor_trapezoidal_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `float` | none | The coverage probability. | Finite, greater than 0 and less than 1. |
  | `beta` | `float` | none | The shape of the trapezoid. 0 is a triangle and 1 is a rectangle. | Finite, from 0 to 1. |

- **Result:** `float`, no unit. The coverage factor.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `p` is 0 or less, 1 or more, or not finite, or `beta` is not from 0 to 1. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathgum as g

print(f"{g.coverage_factor_trapezoidal(0.95, 0.5):.6f}")
```

Output:

```text
1.766626
```

- **Method:** It finds the half-width of the central part of the trapezoid that holds the probability p, and divides it by the standard deviation.

### `coverage_probability_trapezoidal`

**In plain words:** Gives the coverage probability for a trapezoid-shaped result, for a chosen coverage factor.

- **Call:** `coverage_probability_trapezoidal(k: float, beta: float) -> float`. The form `coverage_probability_trapezoidal_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `k` | `float` | none | The coverage factor. | Not negative. Infinity is allowed. |
  | `beta` | `float` | none | The shape of the trapezoid. 0 is a triangle and 1 is a rectangle. | Finite, from 0 to 1. |

- **Result:** `float`, from 0 to 1. The coverage probability.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `k` is negative or NaN, or `beta` is not from 0 to 1. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathgum as g

print(f"{g.coverage_probability_trapezoidal(1.5, 0.5):.6f}")
```

Output:

```text
0.867409
```

- **Method:** It is the inverse of `coverage_factor_trapezoidal`: it finds the probability inside plus or minus k standard deviations.

### `coverage_factor_arcsine`

**In plain words:** Gives the coverage factor for an arcsine-shaped result, for a chosen coverage probability.

- **Call:** `coverage_factor_arcsine(p: float) -> float`. The form `coverage_factor_arcsine_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `float` | none | The coverage probability. | Finite, greater than 0 and less than 1. |

- **Result:** `float`, no unit. The coverage factor.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `p` is not finite, or is 0 or less, or is 1 or more. Give `p` greater than 0 and less than 1.

- **Example:**

```python
import pyrmathgum as g

print(f"{g.coverage_factor_arcsine(0.95):.6f}")
```

Output:

```text
1.409854
```

- **Method:** It computes k = sqrt(2) times sin(pi p / 2).

### `coverage_region_probability`

**In plain words:** Gives the probability that a result with several outputs is inside a region of size k around its estimate.

- **Call:** `coverage_region_probability(k: float, m: int) -> float`. The form `coverage_region_probability_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `k` | `float` | none | The coverage factor. | Not negative. Infinity is allowed. |
  | `m` | `int` | none | The number of outputs. | From 1 to 100. |

- **Result:** `float`, from 0 to 1. The coverage probability.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `k` is negative or NaN, or `m` is not from 1 to 100. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathgum as g

print(f"{g.coverage_region_probability(2.0, 2):.6f}")
```

Output:

```text
0.864665
```

- **Method:** It uses the chi-square distribution with m degrees of freedom: p = P(chi-square <= k squared).

### `coverage_region_factor`

**In plain words:** Gives the size k of the region around the estimate of a result with several outputs, for a chosen coverage probability.

- **Call:** `coverage_region_factor(p: float, m: int) -> float`. The form `coverage_region_factor_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `float` | none | The coverage probability. | Finite, greater than 0 and less than 1. |
  | `m` | `int` | none | The number of outputs. | From 1 to 100. |

- **Result:** `float`, no unit. The coverage factor k.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `p` is 0 or less, 1 or more, or not finite, or `m` is not from 1 to 100. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathgum as g

print(f"{g.coverage_region_factor(0.95, 2):.6f}")
```

Output:

```text
2.447747
```

- **Method:** It solves the chi-square equation of `coverage_region_probability` for k.


### `uncertainty_budget`

**In plain words:** Does the whole job in one call. It finds the result, its uncertainty and the range to report. Use it when you want one answer and not each step.

- **Call:** `uncertainty_budget(model: Taylor, x: Sequence[float], u: Sequence[float], nu: Sequence[float], r: Sequence[float], p: float, work: MutableSequence[float], c: MutableSequence[float]) -> tuple[float, ...]`. The form `uncertainty_budget_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | `Taylor` | none | A dual-number model (see Number types). It gets pairs `(value, derivative)` and returns `(value, [derivative])`. | Must return finite values. |
  | `x` | `Sequence[float]` | unit of each input | The input values. | Not empty. Each value is finite. |
  | `u` | `Sequence[float]` | unit of each input | The standard uncertainty of each input. | Each value is finite and not negative. Same length as the other lists. |
  | `nu` | `Sequence[float]` | none | The degrees of freedom of each input. | Each value is greater than 0. Infinity is allowed. |
  | `r` | `Sequence[float]` | none | The correlation matrix (n times n values), or an empty list for independent inputs. | With a matrix, every `nu` must be infinity. |
  | `p` | `float` | none | The coverage probability. | Finite, greater than 0 and less than 1. |
  | `work` | `MutableSequence[float]` | none | A list that the call accepts and does not use. Give `[]`. | Any list. |
  | `c` | `MutableSequence[float]` | result unit per input unit | A fresh `list` of zeros as long as `x`. The function writes the sensitivity coefficients here. | Same length as `x`. |

- **Result:** `tuple` of 5 `float`: the estimate `y`, the combined standard uncertainty, the effective degrees of freedom, the coverage factor and the expanded uncertainty. The function also fills `c`.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): Any step below it fails, or when you give a correlation matrix and a finite degrees-of-freedom value. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathgum as g


def product(x):
    # x holds (value, derivative) pairs; return the value and its derivative.
    return x[0] * x[2], [x[0] * x[3] + x[1] * x[2]]


c = [0.0, 0.0]
budget = g.uncertainty_budget(product, [2.0, 3.0], [0.1, 0.2], [9.0, 4.0], [], 0.95, [], c)
print([round(v, 6) for v in budget], c)
```

Output:

```text
[6.0, 0.5, 8.561644, 2.279936, 1.139968] [3.0, 2.0]
```

- **Method:** It runs the sensitivity, combination, degrees-of-freedom and coverage steps in this order.

### `uncertainty_contributions`

**In plain words:** Gives the part that each input adds to the uncertainty of the result.

- **Call:** `uncertainty_contributions(c: Sequence[float], u: Sequence[float], out: MutableSequence[float]) -> float`. The form `uncertainty_contributions_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | `Sequence[float]` | result unit per input unit | The sensitivity coefficient of each input. | Not empty. Each value is finite. |
  | `u` | `Sequence[float]` | unit of each input | The standard uncertainty of each input. | Each value is finite and not negative. Same length as the other lists. |
  | `out` | `MutableSequence[float]` | unit of the result | A fresh `list` of zeros as long as `c`. The function writes \|c\| times u for each input here. | Same length as `c`. |

- **Result:** `float`, unit of the result. The largest contribution. All contributions are in `out`.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): A list is empty, the lists have different lengths, a value is not finite, or `u` is negative. Correct the argument that `error.name` names.
  - `NoValueError` (also a `ArithmeticError`): A term overflows. Use smaller values.

- **Example:**

```python
import pyrmathgum as g

out = [0.0] * 2
largest = g.uncertainty_contributions([1.0, 2.0], [0.3, 0.2], out)
print(largest, out)
```

Output:

```text
0.5 [0.3, 0.4]
```

- **Method:** It computes a_i = |c_i| times u_i for each input.

### `contribution_shares`

**In plain words:** Gives the share of the total variance that each input causes, as fractions that add up to 1.

- **Call:** `contribution_shares(c: Sequence[float], u: Sequence[float], out: MutableSequence[float]) -> float`. The form `contribution_shares_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | `Sequence[float]` | result unit per input unit | The sensitivity coefficient of each input. | Not empty. Each value is finite. |
  | `u` | `Sequence[float]` | unit of each input | The standard uncertainty of each input. | Each value is finite and not negative. Same length as the other lists. |
  | `out` | `MutableSequence[float]` | none | A fresh `list` of zeros as long as `c`. The function writes the shares here. | Same length as `c`. |

- **Result:** `float`, unit of the result. The largest contribution. The shares are in `out`.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): A list is empty, the lists have different lengths, a value is not finite, or `u` is negative. Correct the argument that `error.name` names.
  - `NoValueError` (also a `ArithmeticError`): All contributions are zero, so no share exists. Give at least one input with a non-zero contribution.

- **Example:**

```python
import pyrmathgum as g

out = [0.0] * 2
g.contribution_shares([1.0, 2.0], [0.3, 0.2], out)
print([round(v, 6) for v in out])
```

Output:

```text
[0.36, 0.64]
```

- **Method:** It squares each contribution, scales by the largest one and divides by the sum.

### `relative_uncertainty_power_model`

**In plain words:** Gives the relative uncertainty of a result that is a product of powers of the inputs, for example an area or a volume.

- **Call:** `relative_uncertainty_power_model(p: Sequence[float], x: Sequence[float], u: Sequence[float]) -> float`. The form `relative_uncertainty_power_model_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `Sequence[float]` | none | The power of each input. | Not empty, finite. |
  | `x` | `Sequence[float]` | unit of each input | The input values. | Finite and not zero. |
  | `u` | `Sequence[float]` | unit of each input | The standard uncertainty of each input. | Each value is finite and not negative. Same length as the other lists. |

- **Result:** `float`, no unit. The relative uncertainty of the result (0.01 means 1 percent).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): A list is empty, the lists have different lengths, an `x` is zero, a value is not finite, or `u` is negative. Correct the argument that `error.name` names.
  - `NoValueError` (also a `ArithmeticError`): A term overflows. Use smaller values.

- **Example:**

```python
import pyrmathgum as g

print(f"{g.relative_uncertainty_power_model([1.0, 1.0], [2.0, 3.0], [0.1, 0.2]):.6f}")
```

Output:

```text
0.083333
```

- **Method:** It computes sqrt(sum of (p_i u_i / x_i) squared).


### `uniform_open`

**In plain words:** Turns random bits into a random number between 0 and 1. The number is never exactly 0 and never exactly 1.

- **Call:** `uniform_open(bits: int) -> float`. The form `uniform_open_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `bits` | `int` | none | 64 random bits. | An `int` from 0 to 2**64 - 1. |

- **Result:** `float`, no unit. A number greater than 0 and less than 1.

- **Errors:**

  - None. This function never raises an error.

- **Example:**

```python
import pyrmathgum as g

print(f"{g.uniform_open(0x8000000000000000):.6f}")
```

Output:

```text
0.500000
```

- **Method:** It uses the top bits of the integer and adds one half, so that the value is exact.

### `sample`

**In plain words:** Draws one random value from a distribution that you describe. Use it to try one possible value of an input.

- **Call:** `sample(distribution: Distribution, rng: Callable[[], int]) -> float`. The form `sample_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `distribution` | `Distribution` | none | A `Distribution`. `kind` is a `DistributionKind`. `a`, `b` and `c` are its numbers (see Number types). | Valid for its kind. |
  | `rng` | `Callable[[], int]` | none | Your random source: a function with no argument that returns a 64-bit unsigned integer. | Must return an `int` from 0 to 2**64 - 1. |

- **Result:** `float`, unit of the quantity. One random value.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): A number is not finite, a standard deviation or scale is negative, `upper` is not greater than `lower`, the mode is outside the bounds, the degrees of freedom are not positive, or a gamma draw does not converge. Correct the argument that `error.name` names.
  - `NoConvergenceError` (also an `ArithmeticError`): the calculation does not converge. Check that the arguments are not extreme.

- **Example:**

```python
import pyrmathgum as g


def make_rng(seed):
    state = [seed]
    mask = (1 << 64) - 1

    def rng():
        state[0] = (state[0] + 0x9E3779B97F4A7C15) & mask
        z = state[0]
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & mask
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & mask
        return z ^ (z >> 31)

    return rng


d = g.Distribution(g.DistributionKind.NORMAL, 10.0, 0.2)
print(f"{g.sample(d, make_rng(1)):.6f}")
```

Output:

```text
9.994350
```

- **Method:** It uses the Box-Muller method for the normal distribution and the Marsaglia-Tsang method for the gamma draw of the Student t distribution.

### `mc_summary`

**In plain words:** Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. Use it when you ran the trials yourself.

- **Call:** `mc_summary(values: MutableSequence[float], p: float) -> tuple[float, ...]`. The form `mc_summary_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `values` | `MutableSequence[float]` | unit of the result | The model values of all trials. The function sorts this list in place. | Each value is finite. The list must be long enough for `p`. |
  | `p` | `float` | none | The coverage probability. | Finite, greater than 0 and less than 1. |

- **Result:** `tuple` of 6 `float`: mean, standard uncertainty, low and high end of the symmetric range, low and high end of the shortest range. All in the unit of the result.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): A value is not finite, `p` is outside 0 to 1, or the list is too short for `p`. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathgum as g

values = [float(i) for i in range(1, 101)]
print([round(v, 6) for v in g.mc_summary(values, 0.95)])
```

Output:

```text
[50.5, 29.011492, 3.0, 98.0, 1.0, 96.0]
```

- **Method:** It sorts the values, finds the mean and standard deviation, and reads the range ends from the sorted list.

### `mc_multivariate_summary`

**In plain words:** Takes Monte Carlo values of several outputs and gives the mean of each output and the covariance matrix.

- **Call:** `mc_multivariate_summary(values: Sequence[float], m: int, estimate: MutableSequence[float], covariance: MutableSequence[float]) -> int`. The form `mc_multivariate_summary_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `values` | `Sequence[float]` | unit of the results | The trial values, row by row (m values for each trial). | Finite. At least 2 trials. |
  | `m` | `int` | none | The number of outputs. | Greater than 0. It divides the length of `values`. |
  | `estimate` | `MutableSequence[float]` | unit of the results | A fresh `list` of zeros of length m. The function writes the means here. | Length m. |
  | `covariance` | `MutableSequence[float]` | unit of result squared | A fresh `list` of zeros of length m times m. The function writes the covariance matrix here. | Length m times m. |

- **Result:** `int`, a status. It is 0. The results are in `estimate` and `covariance`.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `m` is 0, a list has the wrong length, there are fewer than 2 trials or a value is not finite. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathgum as g

values = [1.0, 2.0, 2.0, 3.9, 3.0, 6.1, 4.0, 8.0]
estimate = [0.0] * 2
covariance = [0.0] * 4
g.mc_multivariate_summary(values, 2, estimate, covariance)
print(estimate, [round(v, 6) for v in covariance])
```

Output:

```text
[2.5, 5.0] [1.666667, 3.366667, 3.366667, 6.806667]
```

- **Method:** It computes the mean of each output and the sample covariance with divisor M - 1, where M is the number of trials.

### `mc_coverage_region_factor`

**In plain words:** Finds the size k of the region around the estimate that holds a share p of the Monte Carlo trials of a result with several outputs.

- **Call:** `mc_coverage_region_factor(values: Sequence[float], m: int, estimate: Sequence[float], covariance: Sequence[float], p: float, work: MutableSequence[float]) -> float`. The form `mc_coverage_region_factor_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `values` | `Sequence[float]` | unit of the results | The trial values, row by row (m values for each trial). | Finite. |
  | `m` | `int` | none | The number of outputs. | Greater than 0. It divides the length of `values`. |
  | `estimate` | `Sequence[float]` | unit of the results | The mean of each output, as `mc_multivariate_summary` gives it. | Finite, length m. |
  | `covariance` | `Sequence[float]` | unit of result squared | The covariance matrix, row by row. | Finite, length m times m. |
  | `p` | `float` | none | The coverage probability. | Finite, greater than 0 and less than 1. |
  | `work` | `MutableSequence[float]` | none | A fresh `list` of zeros of length m times m plus the number of trials. | At least that length. |

- **Result:** `float`, no unit. The coverage factor k.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An argument is out of its limits, or no trial lies in the region. Correct the argument that `error.name` names.
  - `NoValueError` (also a `ArithmeticError`): The covariance matrix is not positive definite. Check `covariance`.

- **Example:**

```python
import pyrmathgum as g

values = [1.0, 2.0, 2.0, 3.9, 3.0, 6.1, 4.0, 8.0, 5.0, 9.9]
estimate = [0.0] * 2
covariance = [0.0] * 4
g.mc_multivariate_summary(values, 2, estimate, covariance)
k = g.mc_coverage_region_factor(values, 2, estimate, covariance, 0.8, [0.0] * 9)
print(f"{k:.6f}")
```

Output:

```text
1.460593
```

- **Method:** It scales each trial by the Cholesky factor of the covariance. It then takes the distance at rank floor(pM + 1/2) among the sorted distances.

### `monte_carlo_fixed`

**In plain words:** Finds the uncertainty of a result by trying a fixed number of random inputs. Use it when the simple method does not fit your model.

- **Call:** `monte_carlo_fixed(model: Callable[[list[float]], float], inputs: Sequence[Distribution], rng: Callable[[], int], p: float, x: MutableSequence[float], values: MutableSequence[float]) -> tuple[float, ...]`. The form `monte_carlo_fixed_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | `Callable[[list[float]], float]` | none | A function `model(x: list[float]) -> float`. | Must return a finite `float`. |
  | `inputs` | `Sequence[Distribution]` | none | One `Distribution` for each input. The inputs are independent. | Not empty. |
  | `rng` | `Callable[[], int]` | none | Your random source: a function with no argument that returns a 64-bit unsigned integer. | Must return an `int` from 0 to 2**64 - 1. |
  | `p` | `float` | none | The coverage probability. | Finite, greater than 0 and less than 1. |
  | `x` | `MutableSequence[float]` | unit of each input | A fresh `list` of zeros as long as `inputs`. A work list. | Same length as `inputs`. |
  | `values` | `MutableSequence[float]` | unit of the result | A fresh `list` of zeros. Its length is the number of trials. | Long enough for `p`. |

- **Result:** `tuple` of 6 `float`: mean, standard uncertainty, low and high end of the symmetric range, low and high end of the shortest range.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `inputs` is empty, a list has the wrong length, `p` is outside 0 to 1, a distribution is not valid, the model gives a value that is not finite, or `values` is too short for `p`. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathgum as g


def make_rng(seed):
    state = [seed]
    mask = (1 << 64) - 1

    def rng():
        state[0] = (state[0] + 0x9E3779B97F4A7C15) & mask
        z = state[0]
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & mask
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & mask
        return z ^ (z >> 31)

    return rng


def product(x):
    return x[0] * x[1]


inputs = [
    g.Distribution(g.DistributionKind.NORMAL, 10.0, 0.2),
    g.Distribution(g.DistributionKind.RECTANGULAR, 1.0, 3.0),
]
summary = g.monte_carlo_fixed(product, inputs, make_rng(1), 0.95, [0.0] * 2, [0.0] * 20000)
print([round(v, 4) for v in summary])
```

Output:

```text
[19.9579, 5.8078, 10.4555, 29.6068, 10.2509, 29.3116]
```

- **Method:** It draws each input, runs the model, and summarises all values with `mc_summary`.

### `monte_carlo_fixed_correlated`

**In plain words:** Runs a Monte Carlo test for inputs that follow the normal distribution and are linked to each other, with a fixed number of trials.

- **Call:** `monte_carlo_fixed_correlated(model: Callable[[list[float]], float], mean: Sequence[float], v: Sequence[float], rng: Callable[[], int], p: float, work: MutableSequence[float], values: MutableSequence[float]) -> tuple[float, ...]`. The form `monte_carlo_fixed_correlated_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | `Callable[[list[float]], float]` | none | A function `model(x: list[float]) -> float`. | Must return a finite `float`. |
  | `mean` | `Sequence[float]` | unit of each input | The mean of each input. | Not empty, finite. |
  | `v` | `Sequence[float]` | unit of input squared | The covariance matrix of the inputs, row by row. | Finite, symmetric, not negative on the diagonal. |
  | `rng` | `Callable[[], int]` | none | Your random source: a function with no argument that returns a 64-bit unsigned integer. | Must return an `int` from 0 to 2**64 - 1. |
  | `p` | `float` | none | The coverage probability. | Finite, greater than 0 and less than 1. |
  | `work` | `MutableSequence[float]` | none | A fresh `list` of zeros of length n times n plus 2n. | At least that length. |
  | `values` | `MutableSequence[float]` | unit of the result | A fresh `list` of zeros. Its length is the number of trials. | Long enough for `p`. |

- **Result:** `tuple` of 6 `float`: mean, standard uncertainty, low and high end of the symmetric range, low and high end of the shortest range.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An argument is out of its limits, or a list has the wrong length. Correct the argument that `error.name` names.
  - `NoValueError` (also a `ArithmeticError`): The covariance matrix is not positive semi-definite, or the model gives a value that is not finite. Check `v` and the model.

- **Example:**

```python
import pyrmathgum as g


def make_rng(seed):
    state = [seed]
    mask = (1 << 64) - 1

    def rng():
        state[0] = (state[0] + 0x9E3779B97F4A7C15) & mask
        z = state[0]
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & mask
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & mask
        return z ^ (z >> 31)

    return rng


def total(x):
    return x[0] + x[1]


summary = g.monte_carlo_fixed_correlated(
    total, [1.0, 2.0], [0.04, 0.02, 0.02, 0.09], make_rng(1), 0.95, [0.0] * 8, [0.0] * 20000
)
print([round(v, 4) for v in summary])
```

Output:

```text
[3.0007, 0.4122, 2.1847, 3.7979, 2.1967, 3.8058]
```

- **Method:** It draws z from the standard normal, sets x = mean + L z with L the Cholesky factor of v, and summarises the model values.

### `monte_carlo_adaptive`

**In plain words:** Finds the uncertainty by trying batches of random inputs until the answer is stable. Use it when you do not know how many trials you need.

- **Call:** `monte_carlo_adaptive(model: Callable[[list[float]], float], inputs: Sequence[Distribution], rng: Callable[[], int], p: float, significant_digits: int, x: MutableSequence[float], values: MutableSequence[float]) -> tuple[float, ...]`. The form `monte_carlo_adaptive_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `model` | `Callable[[list[float]], float]` | none | A function `model(x: list[float]) -> float`. | Must return a finite `float`. |
  | `inputs` | `Sequence[Distribution]` | none | One `Distribution` for each input. The inputs are independent. | Not empty. |
  | `rng` | `Callable[[], int]` | none | Your random source: a function with no argument that returns a 64-bit unsigned integer. | Must return an `int` from 0 to 2**64 - 1. |
  | `p` | `float` | none | The coverage probability. | Finite, greater than 0 and less than 1. |
  | `significant_digits` | `int` | digits | The number of digits that must be stable. | From 1 to 15. |
  | `x` | `MutableSequence[float]` | unit of each input | A fresh `list` of zeros as long as `inputs`. A work list. | Same length as `inputs`. |
  | `values` | `MutableSequence[float]` | unit of the result | A fresh `list` of zeros. Its length is the most trials the run can make. | Long enough to reach the stable answer. |

- **Result:** `tuple` of 9 numbers: the six summary values of `monte_carlo_fixed`, then the number of trials (`int`), the number of batches (`int`) and the numerical tolerance (`float`).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `inputs` is empty, a list has the wrong length, `p` is outside 0 to 1, `significant_digits` is outside 1 to 15, a distribution is not valid, the model gives a value that is not finite, or `values` is too short to reach the stable answer. Correct the argument that `error.name` names.

- **Example:**

```python
import pyrmathgum as g


def make_rng(seed):
    state = [seed]
    mask = (1 << 64) - 1

    def rng():
        state[0] = (state[0] + 0x9E3779B97F4A7C15) & mask
        z = state[0]
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & mask
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & mask
        return z ^ (z >> 31)

    return rng


def product(x):
    return x[0] * x[1]


inputs = [
    g.Distribution(g.DistributionKind.NORMAL, 10.0, 0.2),
    g.Distribution(g.DistributionKind.RECTANGULAR, 1.0, 3.0),
]
result = g.monte_carlo_adaptive(product, inputs, make_rng(1), 0.95, 2, [0.0] * 2, [0.0] * 400000)
print([round(v, 4) for v in result[:2]], result[6], result[7])
```

Output:

```text
[20.0285, 5.7907] 100000 10
```

- **Method:** It adds batches of 10,000 trials and stops when the results agree to the digits you asked for.

### `gum_validation`

**In plain words:** Checks if the GUM result and the Monte Carlo result agree, within a tolerance that depends on the digits that you trust.

- **Call:** `gum_validation(y: float, u_expanded: float, low: float, high: float, u_mc: float, significant_digits: int) -> tuple[float, ...]`. The form `gum_validation_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `y` | `float` | unit of the result | The GUM estimate. | Finite. |
  | `u_expanded` | `float` | unit of the result | The GUM expanded uncertainty. | Finite and not negative. |
  | `low` | `float` | unit of the result | The low end of the Monte Carlo range. | Finite. |
  | `high` | `float` | unit of the result | The high end of the Monte Carlo range. | Finite and not less than `low`. |
  | `u_mc` | `float` | unit of the result | The Monte Carlo standard uncertainty. | Finite and greater than 0. |
  | `significant_digits` | `int` | digits | The number of digits of `u_mc` to trust. | From 1 to 6. |

- **Result:** `tuple` of 4 `float`: the lower difference, the upper difference, the numerical tolerance and the flag (1.0 when the GUM result is valid, else 0.0).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An argument is not finite or is out of its limits, or `significant_digits` is not from 1 to 6. Correct the argument that `error.name` names.
  - `NoValueError` (also a `ArithmeticError`): A difference overflows. Use smaller values.

- **Example:**

```python
import pyrmathgum as g

result = g.gum_validation(10.0, 1.0, 9.004, 10.996, 0.5, 2)
print([round(v, 6) for v in result])
```

Output:

```text
[0.004, 0.004, 0.005, 1.0]
```

- **Method:** It compares y - U with the low end and y + U with the high end. Each difference must be at most half of the last trusted digit of `u_mc`.

### `conformity_probability`

**In plain words:** Gives the chance that the true value is inside the tolerance, from a measured value and its uncertainty.

- **Call:** `conformity_probability(y: float, u: float, nu: float, lower: float | None, upper: float | None) -> float`. The form `conformity_probability_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `y` | `float` | unit of the quantity | Measured value. | Finite. |
  | `u` | `float` | unit of the quantity | Standard uncertainty of `y`. | Finite, above 0. |
  | `nu` | `float` | none | Degrees of freedom. `math.inf` gives the normal distribution. | Above 0, or infinite. |
  | `lower` | `float` or `None` | unit of the quantity | Lower tolerance limit. `None` means no lower limit. | Below `upper` when both are given. |
  | `upper` | `float` or `None` | unit of the quantity | Upper tolerance limit. `None` means no upper limit. | Above `lower` when both are given. |

- **Result:** `float`, a probability from 0 to 1.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `u` is not above 0, or `lower` is not below `upper`.

- **Example:**

```python
import math
import pyrmathgum as g

result = g.conformity_probability(10.0, 0.5, math.inf, 9.0, 11.0)
print(result)
```

Output:

```text
0.9544997361036416
```

- **Method:** It writes the probability of the standardised limits from the normal or Student t distribution.

### `nonconformance_probability`

**In plain words:** Gives the chance that the true value is outside the tolerance. It is the partner of `conformity_probability`, and it keeps accuracy when the chance is very small.

- **Call:** `nonconformance_probability(y: float, u: float, nu: float, lower: float | None, upper: float | None) -> float`. The form `nonconformance_probability_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `y` | `float` | unit of the quantity | Measured value. | Finite. |
  | `u` | `float` | unit of the quantity | Standard uncertainty of `y`. | Finite, above 0. |
  | `nu` | `float` | none | Degrees of freedom. `math.inf` gives the normal distribution. | Above 0, or infinite. |
  | `lower` | `float` or `None` | unit of the quantity | Lower tolerance limit. `None` means no lower limit. | Below `upper` when both are given. |
  | `upper` | `float` or `None` | unit of the quantity | Upper tolerance limit. `None` means no upper limit. | Above `lower` when both are given. |

- **Result:** `float`, a probability from 0 to 1.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `u` is not above 0, or `lower` is not below `upper`.

- **Example:**

```python
import math
import pyrmathgum as g

result = g.nonconformance_probability(10.0, 0.5, math.inf, 9.0, 11.0)
print(result)
```

Output:

```text
0.04550026389635841
```

- **Method:** It adds the two tail areas outside the limits, each written from its own tail.

### `acceptance_limits`

**In plain words:** Gives the limits inside which a measured value must fall so that the conformity probability is at least a chosen value.

- **Call:** `acceptance_limits(lower: float, upper: float, u: float, min_probability: float) -> tuple[float, float]`. The form `acceptance_limits_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `lower` | `float` | unit of the quantity | Lower tolerance limit. | Below `upper`. |
  | `upper` | `float` | unit of the quantity | Upper tolerance limit. | Above `lower`. |
  | `u` | `float` | unit of the quantity | Standard uncertainty. | Finite, above 0. |
  | `min_probability` | `float` | none | Smallest accepted conformity probability. | Above 0 and below 1. |

- **Result:** `tuple` of two floats: the lower and the upper acceptance limit.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is out of range (the error names it), or `NoValueError` when no value reaches the probability.

- **Example:**

```python
import math
import pyrmathgum as g

result = g.acceptance_limits(9.0, 11.0, 0.5, 0.95)
print(result)
```

Output:

```text
(9.8981063602981, 10.1018936397019)
```

- **Method:** It uses the normal quantile for one limit, or a bisection for two limits.

### `guard_band_simple`

**In plain words:** Gives the width of a guard band from an expanded uncertainty and a multiplier.

- **Call:** `guard_band_simple(expanded_uncertainty: float, multiplier: float) -> float`. The form `guard_band_simple_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `expanded_uncertainty` | `float` | unit of the quantity | Expanded uncertainty. | Finite, not negative. |
  | `multiplier` | `float` | none | Share of the expanded uncertainty. | Finite, not negative. |

- **Result:** `float`, unit of the quantity. The guard band width.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `expanded_uncertainty` or `multiplier` is negative or not finite.

- **Example:**

```python
import math
import pyrmathgum as g

result = g.guard_band_simple(1.0, 0.5)
print(result)
```

Output:

```text
0.5
```

- **Method:** It multiplies the two inputs.

### `acceptance_limits_guarded`

**In plain words:** Gives the acceptance limits that you get when you pull each tolerance limit in by a guard band.

- **Call:** `acceptance_limits_guarded(lower: float, upper: float, w: float) -> tuple[float, float]`. The form `acceptance_limits_guarded_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `lower` | `float` | unit of the quantity | Lower tolerance limit. | Below `upper`. |
  | `upper` | `float` | unit of the quantity | Upper tolerance limit. | Above `lower`. |
  | `w` | `float` | unit of the quantity | Guard band width. | Not negative, and smaller than half of the tolerance. |

- **Result:** `tuple` of two floats: the lower and the upper acceptance limit.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `w` is out of range, or `lower` is not below `upper`.

- **Example:**

```python
import math
import pyrmathgum as g

result = g.acceptance_limits_guarded(9.0, 11.0, 0.2)
print(result)
```

Output:

```text
(9.2, 10.8)
```

- **Method:** It adds `w` to the lower limit and subtracts it from the upper limit.

### `decision`

**In plain words:** Tells you to accept or reject an item. You choose a rule: simple acceptance, a guard band or a smallest conformity probability.

- **Call:** `decision(y: float, u: float, lower: float | None, upper: float | None, rule: str = "simple", parameter: float = 0.0) -> tuple[str, float]`. The form `decision_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `y` | `float` | unit of the quantity | Measured value. | Finite. |
  | `u` | `float` | unit of the quantity | Standard uncertainty of `y`. | Finite, above 0. |
  | `lower` | `float` or `None` | unit of the quantity | Lower tolerance limit. `None` means no lower limit. | Below `upper` when both are given. |
  | `upper` | `float` or `None` | unit of the quantity | Upper tolerance limit. `None` means no upper limit. | Above `lower` when both are given. |
  | `rule` | `str` | none | `"simple"`, `"guard_band"` or `"min_probability"`. | One of the three names. |
  | `parameter` | `float` | see rule | Guard band width, or the smallest probability. Not used by the simple rule. | Valid for the rule. |

- **Result:** `tuple`: `"accept"` or `"reject"`, and the conformity probability.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `ValueError` for an unknown rule. `InvalidInputError` for a bad number.

- **Example:**

```python
import math
import pyrmathgum as g

result = g.decision(10.0, 0.5, 9.0, 11.0, "guard_band", 0.2)
print(result)
```

Output:

```text
('accept', 0.9544997361036416)
```

- **Method:** It checks `y` against the limits of the rule and reports the probability.

### `measurement_capability_index`

**In plain words:** Gives how well the measurement process fits the tolerance: the tolerance width over six times the uncertainty.

- **Call:** `measurement_capability_index(lower: float, upper: float, u: float) -> float`. The form `measurement_capability_index_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `lower` | `float` | unit of the quantity | Lower tolerance limit. | Below `upper`. |
  | `upper` | `float` | unit of the quantity | Upper tolerance limit. | Above `lower`. |
  | `u` | `float` | unit of the quantity | Standard uncertainty. | Finite, above 0. |

- **Result:** `float`, no unit.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `u` is not above 0, or `lower` is not below `upper`.

- **Example:**

```python
import math
import pyrmathgum as g

result = g.measurement_capability_index(9.0, 11.0, 0.1)
print(result)
```

Output:

```text
5.0
```

- **Method:** It divides `upper - lower` by `6 u`.

### `test_uncertainty_ratio`

**In plain words:** Gives the tolerance width over the expanded uncertainty.

- **Call:** `test_uncertainty_ratio(lower: float, upper: float, expanded_uncertainty: float) -> float`. The form `test_uncertainty_ratio_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `lower` | `float` | unit of the quantity | Lower tolerance limit. | Below `upper`. |
  | `upper` | `float` | unit of the quantity | Upper tolerance limit. | Above `lower`. |
  | `expanded_uncertainty` | `float` | unit of the quantity | Expanded uncertainty. | Finite, above 0. |

- **Result:** `float`, no unit.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `expanded_uncertainty` is not above 0, or `lower` is not below `upper`.

- **Example:**

```python
import math
import pyrmathgum as g

result = g.test_uncertainty_ratio(9.0, 11.0, 0.2)
print(result)
```

Output:

```text
5.0
```

- **Method:** It divides `upper - lower` by twice the expanded uncertainty.

### `consumer_risk`

**In plain words:** Gives the chance that an accepted item is out of tolerance, for a given acceptance interval and a known spread of the process.

- **Call:** `consumer_risk(y0: float, u0: float, lower: float | None, upper: float | None, a_lower: float | None, a_upper: float | None, u_m: float) -> float`. The form `consumer_risk_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `y0` | `float` | unit of the quantity | Mean of the process. | Finite. |
  | `u0` | `float` | unit of the quantity | Standard deviation of the process. | Finite, above 0. |
  | `lower` | `float` or `None` | unit of the quantity | Lower tolerance limit. `None` means no lower limit. | Below `upper` when both are given. |
  | `upper` | `float` or `None` | unit of the quantity | Upper tolerance limit. `None` means no upper limit. | Above `lower` when both are given. |
  | `a_lower` | `float or None` | unit of the quantity | Lower acceptance limit. `None` means none. | Finite or `None`. |
  | `a_upper` | `float or None` | unit of the quantity | Upper acceptance limit. `None` means none. | Finite or `None`. |
  | `u_m` | `float` | unit of the quantity | Standard uncertainty of the measurement. | Finite, above 0. |

- **Result:** `float`, a probability from 0 to 1.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is out of range (the error names it), or `NoValueError` when the integral needs more than two million panels.

- **Example:**

```python
import math
import pyrmathgum as g

result = g.consumer_risk(10.0, 0.3, 9.0, 11.0, 9.2, 10.8, 0.1)
print(result)
```

Output:

```text
6.256759485858953e-06
```

- **Method:** It integrates the process density over the accepted values that are out of tolerance.

### `producer_risk`

**In plain words:** Gives the chance that a good item is rejected, for a given acceptance interval and a known spread of the process.

- **Call:** `producer_risk(y0: float, u0: float, lower: float | None, upper: float | None, a_lower: float | None, a_upper: float | None, u_m: float) -> float`. The form `producer_risk_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `y0` | `float` | unit of the quantity | Mean of the process. | Finite. |
  | `u0` | `float` | unit of the quantity | Standard deviation of the process. | Finite, above 0. |
  | `lower` | `float` or `None` | unit of the quantity | Lower tolerance limit. `None` means no lower limit. | Below `upper` when both are given. |
  | `upper` | `float` or `None` | unit of the quantity | Upper tolerance limit. `None` means no upper limit. | Above `lower` when both are given. |
  | `a_lower` | `float or None` | unit of the quantity | Lower acceptance limit. `None` means none. | Finite or `None`. |
  | `a_upper` | `float or None` | unit of the quantity | Upper acceptance limit. `None` means none. | Finite or `None`. |
  | `u_m` | `float` | unit of the quantity | Standard uncertainty of the measurement. | Finite, above 0. |

- **Result:** `float`, a probability from 0 to 1.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is out of range (the error names it), or `NoValueError` when the integral needs more than two million panels.

- **Example:**

```python
import math
import pyrmathgum as g

result = g.producer_risk(10.0, 0.3, 9.0, 11.0, 9.2, 10.8, 0.1)
print(result)
```

Output:

```text
0.010560172479093787
```

- **Method:** It integrates the process density over the rejected values that are in tolerance.

### `en_number`

**In plain words:** Gives the En score of a laboratory against a reference, from the expanded uncertainties.

- **Call:** `en_number(x: float, expanded_u_x: float, x_ref: float, expanded_u_ref: float) -> float`. The form `en_number_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | unit of the quantity | Laboratory result. | Finite. |
  | `expanded_u_x` | `float` | unit of the quantity | Expanded uncertainty of `x`. | Finite, above 0. |
  | `x_ref` | `float` | unit of the quantity | Reference value. | Finite. |
  | `expanded_u_ref` | `float` | unit of the quantity | Expanded uncertainty of the reference. | Finite, not negative. |

- **Result:** `float`, no unit. A magnitude of 1 or less is satisfactory.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An uncertainty is out of range, or an input is not finite.

- **Example:**

```python
import math
import pyrmathgum as g

result = g.en_number(10.2, 0.4, 10.0, 0.3)
print(result)
```

Output:

```text
0.3999999999999986
```

- **Method:** It divides `x - x_ref` by the root of the sum of the squares of the two expanded uncertainties.

### `zeta_score`

**In plain words:** Gives the zeta score of a laboratory against a reference, from the standard uncertainties.

- **Call:** `zeta_score(x: float, u_x: float, x_ref: float, u_ref: float) -> float`. The form `zeta_score_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | unit of the quantity | Laboratory result. | Finite. |
  | `u_x` | `float` | unit of the quantity | Standard uncertainty of `x`. | Finite, above 0. |
  | `x_ref` | `float` | unit of the quantity | Reference value. | Finite. |
  | `u_ref` | `float` | unit of the quantity | Standard uncertainty of the reference. | Finite, not negative. |

- **Result:** `float`, no unit. A magnitude of 2 or less is satisfactory.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An uncertainty is out of range, or an input is not finite.

- **Example:**

```python
import math
import pyrmathgum as g

result = g.zeta_score(10.2, 0.2, 10.0, 0.15)
print(result)
```

Output:

```text
0.7999999999999972
```

- **Method:** It divides `x - x_ref` by the root of the sum of the squares of the two standard uncertainties.

### `z_score`

**In plain words:** Gives the z score of a laboratory in a proficiency test.

- **Call:** `z_score(x: float, assigned: float, sigma_pt: float) -> float`. The form `z_score_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | unit of the quantity | Laboratory result. | Finite. |
  | `assigned` | `float` | unit of the quantity | Assigned value. | Finite. |
  | `sigma_pt` | `float` | unit of the quantity | Standard deviation for proficiency assessment. | Finite, above 0. |

- **Result:** `float`, no unit. A magnitude of 2 or less is satisfactory.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `sigma_pt` is not above 0, or an input is not finite.

- **Example:**

```python
import math
import pyrmathgum as g

result = g.z_score(10.4, 10.0, 0.2)
print(result)
```

Output:

```text
2.0000000000000018
```

- **Method:** It divides `x - assigned` by `sigma_pt`.

### `z_prime_score`

**In plain words:** Gives the z prime score, which adds the uncertainty of the assigned value to the spread.

- **Call:** `z_prime_score(x: float, assigned: float, sigma_pt: float, u_assigned: float) -> float`. The form `z_prime_score_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | unit of the quantity | Laboratory result. | Finite. |
  | `assigned` | `float` | unit of the quantity | Assigned value. | Finite. |
  | `sigma_pt` | `float` | unit of the quantity | Standard deviation for proficiency assessment. | Finite, above 0. |
  | `u_assigned` | `float` | unit of the quantity | Standard uncertainty of the assigned value. | Finite, not negative. |

- **Result:** `float`, no unit. A magnitude of 2 or less is satisfactory.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `sigma_pt` or `u_assigned` is out of range, or an input is not finite.

- **Example:**

```python
import math
import pyrmathgum as g

result = g.z_prime_score(10.4, 10.0, 0.2, 0.1)
print(result)
```

Output:

```text
1.7888543819998333
```

- **Method:** It divides `x - assigned` by the root of `sigma_pt` squared plus `u_assigned` squared.

### `score_class`

**In plain words:** Withdrawn: no clear free source. Every call returns `NoValueError`. See [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-gum/blob/main/docs/WITHDRAWN.md).

- **Call:** `score_class(score: float, kind: str) -> str`. The form `score_class_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `score` | `float` | none | The score. | Not NaN. |
  | `kind` | `str` | none | `"En"`, `"Zeta"`, `"Z"` or `"ZPrime"`. | One of the four names. |

- **Result:** `str`: `"satisfactory"`, `"questionable"` or `"unsatisfactory"`.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): `ValueError` for an unknown kind. `InvalidInputError` when the score is NaN.

- **Example:**

```python
import math
import pyrmathgum as g

try:
    g.score_class(2.5, "Z")
except g.NoValueError as error:
    print(error)
```

Output:

```text
no_value: : withdrawn: no clear free source, see docs/WITHDRAWN.md
```

- **Method:** It compares the magnitude with 1 and 1 (En), or with 2 and 3 (the other kinds).

### `degree_of_equivalence`

**In plain words:** Gives the difference of a laboratory from a reference, its uncertainty and its expanded uncertainty.

- **Call:** `degree_of_equivalence(x: float, u_x: float, x_ref: float, u_ref: float, covariance: float) -> tuple[float, float, float]`. The form `degree_of_equivalence_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | unit of the quantity | Laboratory result. | Finite. |
  | `u_x` | `float` | unit of the quantity | Standard uncertainty of `x`. | Finite, not negative. |
  | `x_ref` | `float` | unit of the quantity | Reference value. | Finite. |
  | `u_ref` | `float` | unit of the quantity | Standard uncertainty of the reference. | Finite, not negative. |
  | `covariance` | `float` | unit squared | Covariance of `x` and `x_ref`. | Finite; the variance of the difference must not be negative. |

- **Result:** `tuple` of three floats: `d`, `u_d` and `2 u_d`.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite, or the variance of the difference is negative.

- **Example:**

```python
import math
import pyrmathgum as g

result = g.degree_of_equivalence(10.2, 0.2, 10.0, 0.1, 0.0)
print(result)
```

Output:

```text
(0.1999999999999993, 0.223606797749979, 0.447213595499958)
```

- **Method:** It gives `d = x - x_ref` and the root of `u_x^2 + u_ref^2 - 2 covariance`.

### `pairwise_degree_of_equivalence`

**In plain words:** Gives the difference of two laboratories, its uncertainty and its expanded uncertainty.

- **Call:** `pairwise_degree_of_equivalence(x_i: float, u_i: float, x_j: float, u_j: float) -> tuple[float, float, float]`. The form `pairwise_degree_of_equivalence_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x_i` | `float` | unit of the quantity | Result of laboratory i. | Finite. |
  | `u_i` | `float` | unit of the quantity | Standard uncertainty of `x_i`. | Finite, not negative. |
  | `x_j` | `float` | unit of the quantity | Result of laboratory j. | Finite. |
  | `u_j` | `float` | unit of the quantity | Standard uncertainty of `x_j`. | Finite, not negative. |

- **Result:** `tuple` of three floats: `d`, `u_d` and `2 u_d`.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): An input is not finite or an uncertainty is negative.

- **Example:**

```python
import math
import pyrmathgum as g

result = g.pairwise_degree_of_equivalence(10.2, 0.2, 10.0, 0.1)
print(result)
```

Output:

```text
(0.1999999999999993, 0.223606797749979, 0.447213595499958)
```

- **Method:** It gives `d = x_i - x_j` and the root of `u_i^2 + u_j^2`.

### `degree_of_equivalence_to_weighted_mean`

**In plain words:** Gives the difference of laboratory number `i` from the weighted mean of all laboratories, with its uncertainty.

- **Call:** `degree_of_equivalence_to_weighted_mean(values: Sequence[float], uncertainties: Sequence[float], i: int) -> tuple[float, float, float]`. The form `degree_of_equivalence_to_weighted_mean_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `values` | `Sequence[float]` | unit of the quantity | Results of the laboratories. | At least 2, finite. |
  | `uncertainties` | `Sequence[float]` | unit of the quantity | Standard uncertainties. | Same length, above 0. |
  | `i` | `int` | none | Index of the laboratory, from 0. | Below the length. |

- **Result:** `tuple` of three floats: `d`, `u_d` and `2 u_d`.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): The lists differ in length, `i` is out of range, or an uncertainty is not above 0.

- **Example:**

```python
import math
import pyrmathgum as g

result = g.degree_of_equivalence_to_weighted_mean([10.0, 10.2, 9.9], [0.1, 0.2, 0.15], 1)
print(result)
```

Output:

```text
(0.19672131147540917, 0.1846574142993931, 0.3693148285987862)
```

- **Method:** It uses the weighted mean with weights `1 / u^2` and `u_d^2 = u_i^2 - u_ref^2`.

### `consistency_chi_square`

**In plain words:** Tests whether the results of the laboratories agree with their weighted mean.

- **Call:** `consistency_chi_square(values: Sequence[float], uncertainties: Sequence[float]) -> tuple[float, int, float]`. The form `consistency_chi_square_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `values` | `Sequence[float]` | unit of the quantity | Results of the laboratories. | At least 2, finite. |
  | `uncertainties` | `Sequence[float]` | unit of the quantity | Standard uncertainties. | Same length, above 0. |

- **Result:** `tuple`: the chi-square value, the degrees of freedom and the p value.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): The lists differ in length, or an uncertainty is not above 0.

- **Example:**

```python
import math
import pyrmathgum as g

result = g.consistency_chi_square([10.0, 10.2, 9.9], [0.1, 0.2, 0.15])
print(result)
```

Output:

```text
(1.4426229508196617, 2, 0.4861143107617577)
```

- **Method:** It sums the squared weighted differences from the weighted mean. The p value uses finite sums for whole degrees of freedom.

### `consensus_dersimonian_laird`

**In plain words:** Gives a consensus value with a between-laboratory variance (dark uncertainty), by the DerSimonian and Laird moment estimate.

- **Call:** `consensus_dersimonian_laird(values: Sequence[float], uncertainties: Sequence[float]) -> tuple[float, ...]`. The form `consensus_dersimonian_laird_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `values` | `Sequence[float]` | unit of the quantity | Results of the laboratories. | At least 2, finite. |
  | `uncertainties` | `Sequence[float]` | unit of the quantity | Standard uncertainties. | Same length, above 0. |

- **Result:** `tuple` of floats: the consensus value, its standard uncertainty and the between-laboratory variance `tau2`.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): The lists differ in length, or an uncertainty is not above 0.

- **Example:**

```python
import math
import pyrmathgum as g

result = g.consensus_dersimonian_laird([10.0, 10.2, 9.9], [0.1, 0.2, 0.15])
print(result)
```

Output:

```text
(10.00327868852459, 0.07682212795973759, 0.0)
```

- **Method:** It estimates `tau2` from the chi-square statistic and weights each result by `1 / (u^2 + tau2)`.

### `consensus_mandel_paule`

**In plain words:** Gives a consensus value with a between-laboratory variance (dark uncertainty), by the Mandel and Paule root.

- **Call:** `consensus_mandel_paule(values: Sequence[float], uncertainties: Sequence[float]) -> tuple[float, ...]`. The form `consensus_mandel_paule_f32` has the same arguments and calculates in f32.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `values` | `Sequence[float]` | unit of the quantity | Results of the laboratories. | At least 2, finite. |
  | `uncertainties` | `Sequence[float]` | unit of the quantity | Standard uncertainties. | Same length, above 0. |

- **Result:** `tuple` of floats: the consensus value, its standard uncertainty and the between-laboratory variance `tau2`.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): The lists differ in length, an uncertainty is not above 0, or `NoConvergenceError`.

- **Example:**

```python
import math
import pyrmathgum as g

result = g.consensus_mandel_paule([10.0, 10.2, 9.9], [0.1, 0.2, 0.15])
print(result)
```

Output:

```text
(10.00327868852459, 0.07682212795973759, 0.0)
```

- **Method:** It finds the `tau2` for which the weighted chi-square equals its degrees of freedom.

## Errors

A call that fails raises an exception. It does not return a status.

```python
import pyrmathgum as g

try:
    g.normal_quantile(1.5)
except g.InvalidInputError as error:
    print(error.status, error.kind, error.kind_name)
    print(error.name, error.position)
    print(error.reason)
    print(error.expected, error.found, error.index)
```

Output:

```text
257 1 invalid_input
p 0
must be finite and strictly between 0 and 1
None None None
```

Each exception class has a Python built-in base class, so a short `except` also works:

- `GumError`: the base class of all failures from the core. It is an `Exception`.
- `InvalidInputError`: an argument is not valid. It is also a `ValueError`.
- `NoValueError`: no result can be shown as a number. It is also an `ArithmeticError`.
- `NoConvergenceError`: an iteration or workspace limit is reached. It is also an `ArithmeticError`.
- `NullPointerError`: a required pointer is missing. It is also a `ValueError`.
- `PanicError`: the core stopped on an internal fault. It is also an `ArithmeticError`.
- `UnknownError`: an unknown failure. It is also an `ArithmeticError`.
- `LibraryNotFoundError`: the package cannot load its library when you import it. It is an `OSError`.

Each `GumError` has these attributes:

- `status`, `kind` and `kind_name`: the code, the number and the name of the kind of error.
- `name`: the name of the argument that is not valid.
- `reason`: a short text.
- `position`: the position of the argument, counted from zero, or `None`. It can differ from the Python position.
- `expected`, `found`, `index`, `expected_value` and `found_value`: more details. Each is `None` when it is not set.

## Number types

Plain `float` arguments use f64 and keep the same results as before. Integers and
`fractions.Fraction` arguments select the ratio form when all real inputs are exact.
An exact result is a `Fraction`; other results are rounded to f64. When a float is
mixed with an integer or fraction, the plain form runs. An integer must fit f64
exactly in a rounded call; `2**53 + 1` raises an error. `bool` is refused.
Ratio components must fit signed 64-bit integers; zero denominators are invalid.

When all real inputs are `numpy.float32`, the same name selects f32. NumPy is
optional and is never imported by the package. The existing `_f32` names still
select f32 explicitly and return Python floats; out-of-range values can raise an error.

```python
from fractions import Fraction
import pyrmathgum as g

print(g.guard_band_simple(0.5, 2.0))
print(g.guard_band_simple(1, 2))
print(g.guard_band_simple(Fraction(1, 3), 2))
print(g.normal_cdf_f32(0.0))
```
Output:
```text
1.0
2
2/3
0.5
```

With NumPy already imported, `g.normal_cdf(numpy.float32(0))` returns `0.5`.

The following functions retain f32 but have no ratio dispatch: `relative_uncertainty_power_model`, `combined_standard_uncertainty`, `combined_standard_uncertainty_correlated`, `combined_standard_uncertainty_covariance`, `degree_of_equivalence_to_weighted_mean`, `consistency_chi_square`, `consensus_dersimonian_laird`, `consensus_mandel_paule`, `decision`, `type_a_evaluation`, `type_a_covariance_of_means`, `type_a_correlation`, `gum_validation`, `effective_degrees_of_freedom`.
Their present C binding has array, callback or structured outputs without a scalar
ratio entry point. Use the existing float inputs; the library adds no allocation.
The shared index marks other ratio forms with `-`, so no ratio form is added here.

The following indexed functions have no Python binding: `type_b_rectangular_batch`, `type_b_triangular_batch`, `type_b_arcsine_batch`, `type_b_degrees_of_freedom_batch`.
They need array output contracts that the present Python binding does not expose.
`score_class` is closed and receives no new forms.
For callbacks and distribution records, use the explicit `_f32` name: the callback
or record determines the real inputs, which cannot be inferred from top-level scalars.

- An argument that is a list of numbers can be any `Sequence[float]`, for example a `list` or a `tuple`.
- A list that a function writes (`out`, `c`, `work`, `values`, `x`, `estimate`, `covariance`) must be a fresh mutable `list`. `mc_summary` sorts its `values` list in place.
- A matrix is a flat list, row by row. A matrix with n rows and n columns has n times n values.
- A random source is a function with no argument that returns an `int` from 0 to 2**64 - 1. You own its state.
- A model for Monte Carlo is a function that gets a `list` of floats and returns a `float`.
- A dual-number model gets a flat list of pairs `(value, derivative)` for each input and returns `(value, [derivative])`. Used by `sensitivity_coefficients` and `uncertainty_budget`.
- A jet model gets a flat list of blocks of 10 coefficients for each input (in the order 1, s, t, s squared, st, t squared, s cubed, s squared t, s t squared, t cubed) and returns `(value, [9 coefficients])`. Used by `mixed_derivatives` and `second_order_standard_uncertainty`.
- `Distribution` is a frozen dataclass with the fields `kind`, `a`, `b` and `c`. The numbers default to 0.
- `DistributionKind` has the values `NORMAL`, `RECTANGULAR`, `TRIANGULAR`, `ARCSINE` and `STUDENT_T`.

  | Kind | `a` | `b` | `c` |
  | --- | --- | --- | --- |
  | `NORMAL` | mean | standard deviation | not used |
  | `RECTANGULAR` | lower limit | upper limit | not used |
  | `TRIANGULAR` | lower limit | mode (most likely value) | upper limit |
  | `ARCSINE` | lower limit | upper limit | not used |
  | `STUDENT_T` | location | scale | degrees of freedom |

The [Python document](https://github.com/ricemath/ricemath-gum/blob/main/docs/python.md) has the details of the package.

## Accuracy

The Python package calls the same Rust code as the Rust crate, so it gives the same results, bit for bit.
A replay test compares every reference result bit for bit. It also compares f32 results, widened to f64.
The [validation report](https://github.com/ricemath/ricemath-gum/blob/main/docs/validation-report.json) records the reference rows, error rows and largest measured error for each documented function in both `f64` and `f32`.
The Monte Carlo functions are random, so they are compared with statistical bounds and not bit for bit.

## Release notes

Newest first.

### Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### Python 0.1.1 (2026-12-11)

First release of `pyrmathgum` on PyPI.

- Python bindings over the C library, for all 43 functions.
- The same results as the Rust crate, bit for bit.
- Safe to call from many threads.
- A checked example in the [Python document](https://github.com/ricemath/ricemath-gum/blob/main/docs/python.md).

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-gum/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-gum/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
