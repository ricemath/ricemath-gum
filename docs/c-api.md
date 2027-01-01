# C library, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-gum/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-gum/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-gum/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-gum/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-gum/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-gum/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-gum/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-gum/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-gum/blob/main/vb/README.md)

Every measurement is a little wrong. A ruler, a scale or a sensor never gives the exact value.
This library tells you how wrong a result can be.
You give it the size of the small errors in each measured value and the rule that turns them into a result.
It gives back one number: how far the result can be from the true value.
For example, you measure a box that is 2 m long and 3 m wide, and each side is wrong by about 0.1 m.
The library tells you how wrong the area of 6 square metres can be.
Laboratories, engineers and scientists use it to report results that other people can trust.

## Install

The C library is in this repository. It is in no package registry. Build it from a checkout:

```sh
cargo build --release -p ricemath-gum-capi
```

- You need Rust and a C compiler. The build gives a static library `target/release/libricemath_gum_capi.a` and a shared library.
- It works on Linux, macOS and Windows. The header uses C99 types and also works in C++.
- On Linux, compile a C99 program with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_gum_capi.a -ldl -lpthread -lm -o prog
./prog
```

- Or link with the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_gum_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The shared library names itself by its install name (`@rpath/libricemath_gum_capi.dylib` on macOS) or its SONAME (`libricemath_gum_capi.so` on Linux), so a program finds it through the path set at link time or a standard folder, not through the build folder.

Include the header in your program:

```c
#include "ricemath_gum.h"
```

## Quick start

A program that gets a result:

```c
#include <stdio.h>
#include "ricemath_gum.h"

int main(void) {
    double c[] = {3, 4};
    double u[] = {1, 1};
    double out = 0;
    int32_t status = rm_gum_combined_standard_uncertainty(c, 2, u, 2, &out, NULL);
    printf("%d %.15g\n", status, out);
    return 0;
}
```

```text
0 5
```

A program that shows an error. The first number is the status. The status is not 0, so the call failed:

```c
#include <stdio.h>
#include "ricemath_gum.h"

int main(void) {
    double out = 0;
    rm_gum_error_detail detail;
    int32_t status = rm_gum_normal_quantile(-1.0, &out, &detail);
    printf("%d %s %s\n", status, rm_gum_error_kind_name(status), detail.field);
    return 0;
}
```

```text
257 invalid_input p
```

Each example in the Functions section is the body of `main` in a program with `#include <stdio.h>` and `#include "ricemath_gum.h"`.

## Functions

Each function `rm_gum_<name>` uses `double`. Each has a form `rm_gum_<name>_f32` that uses `float` (single precision).
Each call returns an `int32_t` status and writes its result to `out`.

| Function | What it does |
|---|---|
| [`rm_gum_combined_standard_uncertainty`](#combined_standard_uncertainty) | Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. |
| [`rm_gum_combined_standard_uncertainty_correlated`](#combined_standard_uncertainty_correlated) | Tells you how uncertain a result is when some inputs are linked to each other. |
| [`rm_gum_combined_standard_uncertainty_covariance`](#combined_standard_uncertainty_covariance) | Tells you how uncertain a result is when you know the covariance table of the inputs. |
| [`rm_gum_sensitivity_coefficients`](#sensitivity_coefficients) | Tells you how much the result changes when you change one input a little. |
| [`rm_gum_mixed_derivatives`](#mixed_derivatives) | Tells you how the result changes when you change two inputs together. |
| [`rm_gum_second_order_standard_uncertainty`](#second_order_standard_uncertainty) | Tells you how uncertain a result is when the model bends a lot. |
| [`rm_gum_effective_degrees_of_freedom`](#effective_degrees_of_freedom) | Tells you how much data supports the final uncertainty. |
| [`rm_gum_type_b_degrees_of_freedom`](#type_b_degrees_of_freedom) | Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. |
| [`rm_gum_normal_cdf`](#normal_cdf) | Tells you how likely it is that a normal value is at or below a given number. |
| [`rm_gum_normal_quantile`](#normal_quantile) | Tells you which value has a given share of the normal values below it. |
| [`rm_gum_student_t_cdf`](#student_t_cdf) | Tells you how likely it is that a Student t value is at or below a given number. |
| [`rm_gum_student_t_quantile`](#student_t_quantile) | Tells you which Student t value has a given share of the values below it. |
| [`rm_gum_coverage_factor`](#coverage_factor) | Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. |
| [`rm_gum_expanded_uncertainty`](#expanded_uncertainty) | Tells you the wide range around your result that holds the true value with the chance you want. |
| [`rm_gum_coverage_probability`](#coverage_probability) | Tells you how likely it is that the true value is inside a range of a given width. |
| [`rm_gum_uncertainty_budget`](#uncertainty_budget) | Does the whole job in one call. |
| [`rm_gum_uniform_open`](#uniform_open) | Turns random bits into a random number between 0 and 1. |
| [`rm_gum_sample`](#sample) | Draws one random value from a distribution that you describe. |
| [`rm_gum_mc_summary`](#mc_summary) | Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. |
| [`rm_gum_monte_carlo_fixed`](#monte_carlo_fixed) | Finds the uncertainty of a result by trying a fixed number of random inputs. |
| [`rm_gum_monte_carlo_adaptive`](#monte_carlo_adaptive) | Finds the uncertainty by trying batches of random inputs until the answer is stable. |
| [`rm_gum_type_a_evaluation`](#type_a_evaluation) | Finds the mean of repeated readings and the uncertainty of that mean. |
| [`rm_gum_type_a_covariance_of_means`](#type_a_covariance_of_means) | Tells you how two sets of repeated readings vary together. |
| [`rm_gum_type_a_correlation`](#type_a_correlation) | Tells you how strongly two sets of repeated readings are linked, as one number from -1 to 1. |
| [`rm_gum_type_b_rectangular`](#type_b_rectangular) | Turns the limits of a device, such as "plus or minus 1", into a standard uncertainty. |
| [`rm_gum_type_b_triangular`](#type_b_triangular) | Turns limits into a standard uncertainty when values near the middle are most likely. |
| [`rm_gum_type_b_arcsine`](#type_b_arcsine) | Turns limits into a standard uncertainty when values near the two ends are most likely. |
| [`rm_gum_type_b_trapezoidal`](#type_b_trapezoidal) | Turns limits into a standard uncertainty for a trapezoid-shaped spread. |
| [`rm_gum_type_b_curvilinear_trapezoidal`](#type_b_curvilinear_trapezoidal) | Turns limits into a standard uncertainty when the limits themselves are not exactly known (a curved trapezoid). |
| [`rm_gum_uncertainty_contributions`](#uncertainty_contributions) | Shows how much each input adds to the uncertainty of the result. |
| [`rm_gum_contribution_shares`](#contribution_shares) | Shows what share of the total variance each input causes. |
| [`rm_gum_relative_uncertainty_power_model`](#relative_uncertainty_power_model) | Finds the relative uncertainty of a result that is a product of inputs, each raised to a power. |
| [`rm_gum_output_covariance`](#output_covariance) | Finds how several results vary together when they share the same inputs. |
| [`rm_gum_output_correlation`](#output_correlation) | Turns the covariance matrix of several results into a correlation matrix. |
| [`rm_gum_coverage_factor_trapezoidal`](#coverage_factor_trapezoidal) | Finds the coverage factor for a result with a trapezoid-shaped spread. |
| [`rm_gum_coverage_probability_trapezoidal`](#coverage_probability_trapezoidal) | Finds the coverage probability for a given coverage factor when the spread is a trapezoid. |
| [`rm_gum_coverage_factor_arcsine`](#coverage_factor_arcsine) | Finds the coverage factor for a result with an arcsine spread. |
| [`rm_gum_coverage_region_probability`](#coverage_region_probability) | Finds the coverage probability of a region around several results at once. |
| [`rm_gum_coverage_region_factor`](#coverage_region_factor) | Finds the coverage factor of a region around several results at once. |
| [`rm_gum_mc_multivariate_summary`](#mc_multivariate_summary) | Turns the Monte Carlo values of several results into an estimate and a covariance matrix. |
| [`rm_gum_mc_coverage_region_factor`](#mc_coverage_region_factor) | Finds the coverage factor of a region around several results from Monte Carlo values. |
| [`rm_gum_monte_carlo_fixed_correlated`](#monte_carlo_fixed_correlated) | Finds the uncertainty by trying a fixed number of random inputs that are linked to each other. |
| [`rm_gum_gum_validation`](#gum_validation) | Checks if the simple GUM range agrees with the Monte Carlo range for the same result. |

Three helpers have no `detail` argument: `const char *rm_gum_version(void)`, `int32_t rm_gum_error_kind(int32_t code)` and `const char *rm_gum_error_kind_name(int32_t code)`.

### `combined_standard_uncertainty`

**In plain words:** Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. Use it when the inputs are not linked to each other.
- **Call:**

```c
int32_t rm_gum_combined_standard_uncertainty(const double *c, size_t c_len, const double *u, size_t u_len, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_combined_standard_uncertainty_f32(const float *c, size_t c_len, const float *u, size_t u_len, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `const double *` | result unit per input unit | The sensitivity coefficients. | Finite. At least one value. Not null. The length is the next argument. |
| `u` | `const double *` | unit of each input | The standard uncertainties. | Finite, 0 or more. Same length as `c`. Not null. The length is the next argument. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The combined standard uncertainty, in the unit of the result.
- **Errors:** The status is not 0 when an input is not finite (NaN or infinity), a standard uncertainty is negative, a list is empty, or the lists have different lengths. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double c[] = {3, 4};
double u[] = {1, 1};
double out = 0;
int32_t status = rm_gum_combined_standard_uncertainty(c, 2, u, 2, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 5
```

- **Method:** It adds the squares of each coefficient times its uncertainty and takes the square root.

### `combined_standard_uncertainty_correlated`

**In plain words:** Tells you how uncertain a result is when some inputs are linked to each other. You give the strength of each link as a correlation number.
- **Call:**

```c
int32_t rm_gum_combined_standard_uncertainty_correlated(const double *c, size_t c_len, const double *u, size_t u_len, const double *r, size_t r_len, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_combined_standard_uncertainty_correlated_f32(const float *c, size_t c_len, const float *u, size_t u_len, const float *r, size_t r_len, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `const double *` | result unit per input unit | The sensitivity coefficients. | Finite. At least one value. Not null. The length is the next argument. |
| `u` | `const double *` | unit of each input | The standard uncertainties. | Finite, 0 or more. Same length as `c`. Not null. The length is the next argument. |
| `r` | `const double *` | none | The correlation matrix, row by row. | Square, symmetric, from -1 to 1. Not null. The length is the next argument. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The combined standard uncertainty, in the unit of the result.
- **Errors:** The status is not 0 when an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is not 1, a value is outside -1 to 1, or the matrix gives a negative variance. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double c[] = {3, 4};
double u[] = {1, 1};
double r[] = {1, 0, 0, 1};
double out = 0;
int32_t status = rm_gum_combined_standard_uncertainty_correlated(c, 2, u, 2, r, 4, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 5
```

- **Method:** It adds the products of two coefficients, two uncertainties and their correlation for every pair of inputs, then takes the square root.

### `combined_standard_uncertainty_covariance`

**In plain words:** Tells you how uncertain a result is when you know the covariance table of the inputs. Use it when you have covariances and not correlations.
- **Call:**

```c
int32_t rm_gum_combined_standard_uncertainty_covariance(const double *c, size_t c_len, const double *v, size_t v_len, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_combined_standard_uncertainty_covariance_f32(const float *c, size_t c_len, const float *v, size_t v_len, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `const double *` | result unit per input unit | The sensitivity coefficients. | Finite. At least one value. Not null. The length is the next argument. |
| `v` | `const double *` | products of input units | The covariance matrix, row by row. | Square, symmetric, not negative. Not null. The length is the next argument. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The combined standard uncertainty, in the unit of the result.
- **Errors:** The status is not 0 when an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is negative, or the matrix gives a negative variance. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double c[] = {3, 4};
double v[] = {1, 0, 0, 1};
double out = 0;
int32_t status = rm_gum_combined_standard_uncertainty_covariance(c, 2, v, 4, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 5
```

- **Method:** It adds the products of two coefficients and their covariance for every pair of inputs, then takes the square root.

### `sensitivity_coefficients`

**In plain words:** Tells you how much the result changes when you change one input a little. It does this for every input, and it also gives you the result itself. You write the model one time and the library does the rest.
- **Call:**

```c
int32_t rm_gum_sensitivity_coefficients(rm_gum_taylor_fn model, void *model_ctx, const double *x, size_t x_len, double *c, size_t c_len, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_sensitivity_coefficients_f32(rm_gum_taylor_fn_f32 model, void *model_ctx, const float *x, size_t x_len, float *c, size_t c_len, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `rm_gum_taylor_fn` | none | The model. In JavaScript, a number: 0 sums the inputs, 1 multiplies them, 2 sums their squares. | One of 0, 1, 2. |
| `model_ctx` | `void *` | none | model_ctx | See the plain words above. |
| `x` | `const double *` | unit of each input | The input values. | Finite. At least one value. Not null. The length is the next argument. |
| `c` | `double *` | result unit per input unit | The sensitivity coefficients. | Finite. At least one value. Not null. The length is the next argument. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The value of the model at `x`, in the unit of the result. The function also fills `c`.
- **Errors:** The status is not 0 when an input is not finite, `x` is empty, a buffer has the wrong length, or the model gives a value that is not finite. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:** The full program in the Quick start and in `capi/examples/example.c` (see Technical notes) shows a call with a callback or with caller buffers.

- **Method:** It runs the model once for each input with dual numbers, which gives exact derivatives and needs no step size.

### `mixed_derivatives`

**In plain words:** Tells you how the result changes when you change two inputs together. You need it when the first-order sensitivities are not enough.
- **Call:**

```c
int32_t rm_gum_mixed_derivatives(rm_gum_taylor_fn model, void *model_ctx, const double *x, size_t x_len, size_t i, size_t j, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_mixed_derivatives_f32(rm_gum_taylor_fn_f32 model, void *model_ctx, const float *x, size_t x_len, size_t i, size_t j, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `rm_gum_taylor_fn` | none | The model. In JavaScript, a number: 0 sums the inputs, 1 multiplies them, 2 sums their squares. | One of 0, 1, 2. |
| `model_ctx` | `void *` | none | model_ctx | See the plain words above. |
| `x` | `const double *` | unit of each input | The input values. | Finite. At least one value. Not null. The length is the next argument. |
| `i` | `size_t` | index | The first input, counted from 0. | Less than the number of inputs. |
| `j` | `size_t` | index | The second input, counted from 0. | Less than the number of inputs. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The value of the model and its derivatives up to order three along the two chosen inputs.
- **Errors:** The status is not 0 when an input is not finite, `x` is empty, `i` or `j` is not less than the length of `x`, the work list has the wrong length, or the model gives a value that is not finite. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:** The full program in the Quick start and in `capi/examples/example.c` (see Technical notes) shows a call with a callback or with caller buffers.

- **Method:** It runs the model with jets, which carry the derivatives through each step of the calculation.

### `second_order_standard_uncertainty`

**In plain words:** Tells you how uncertain a result is when the model bends a lot. The simple method can be too small then. Use this one when the inputs are independent and follow the normal distribution.
- **Call:**

```c
int32_t rm_gum_second_order_standard_uncertainty(rm_gum_taylor_fn model, void *model_ctx, const double *x, size_t x_len, const double *u, size_t u_len, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_second_order_standard_uncertainty_f32(rm_gum_taylor_fn_f32 model, void *model_ctx, const float *x, size_t x_len, const float *u, size_t u_len, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `rm_gum_taylor_fn` | none | The model. In JavaScript, a number: 0 sums the inputs, 1 multiplies them, 2 sums their squares. | One of 0, 1, 2. |
| `model_ctx` | `void *` | none | model_ctx | See the plain words above. |
| `x` | `const double *` | unit of each input | The input values. | Finite. At least one value. Not null. The length is the next argument. |
| `u` | `const double *` | unit of each input | The standard uncertainties. | Finite, 0 or more. Same length as `c`. Not null. The length is the next argument. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The combined standard uncertainty with second-order terms, in the unit of the result.
- **Errors:** The status is not 0 when an input is not finite, a list is empty or has the wrong length, a standard uncertainty is negative, or the result is not a real number. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:** The full program in the Quick start and in `capi/examples/example.c` (see Technical notes) shows a call with a callback or with caller buffers.

- **Method:** It adds the second derivatives of the model to the first-order sum, using jets.

### `effective_degrees_of_freedom`

**In plain words:** Tells you how much data supports the final uncertainty. You need it to choose the right coverage factor when some inputs come from few measurements.
- **Call:**

```c
int32_t rm_gum_effective_degrees_of_freedom(const double *c, size_t c_len, const double *u, size_t u_len, const double *nu, size_t nu_len, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_effective_degrees_of_freedom_f32(const float *c, size_t c_len, const float *u, size_t u_len, const float *nu, size_t nu_len, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `const double *` | result unit per input unit | The sensitivity coefficients. | Finite. At least one value. Not null. The length is the next argument. |
| `u` | `const double *` | unit of each input | The standard uncertainties. | Finite, 0 or more. Same length as `c`. Not null. The length is the next argument. |
| `nu` | `const double *` | none | The degrees of freedom. | Greater than 0. Infinity is allowed. Not null. The length is the next argument. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The effective degrees of freedom, with no unit. It can be infinity.
- **Errors:** The status is not 0 when an input is not finite (except infinity in `nu`), a standard uncertainty is negative, a degrees-of-freedom value is zero or negative, a list is empty or has the wrong length, or all contributions are zero. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double c[] = {3, 4};
double u[] = {1, 1};
double nu[] = {10, 20};
double out = 0;
int32_t status = rm_gum_effective_degrees_of_freedom(c, 2, u, 2, nu, 2, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 29.9043062200957
```

- **Method:** It uses the Welch-Satterthwaite formula, which divides the fourth power of the combined uncertainty by the sum of each contribution to the fourth power over its degrees of freedom.

### `type_b_degrees_of_freedom`

**In plain words:** Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. You say how sure you are of that uncertainty.
- **Call:**

```c
int32_t rm_gum_type_b_degrees_of_freedom(double relative_uncertainty, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_type_b_degrees_of_freedom_f32(float relative_uncertainty, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `relative_uncertainty` | `double` | none | The relative uncertainty of a Type B value. | Finite, greater than 0. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The degrees of freedom, with no unit. A value of 0 gives infinity.
- **Errors:** The status is not 0 when the input is not finite or is negative, or the result is too large to store. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double out = 0;
int32_t status = rm_gum_type_b_degrees_of_freedom(0.1, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 50
```

- **Method:** It divides 1 by two times the square of the relative uncertainty.

### `normal_cdf`

**In plain words:** Tells you how likely it is that a normal value is at or below a given number. The number is counted in standard deviations from the mean.
- **Call:**

```c
int32_t rm_gum_normal_cdf(double z, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_normal_cdf_f32(float z, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `double` | none | The value to test. | Finite. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The cumulative probability, from 0 to 1.
- **Errors:** The status is not 0 when `z` is NaN. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double out = 0;
int32_t status = rm_gum_normal_cdf(1.96, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.97500210485178
```

- **Method:** It evaluates the normal distribution function with the error function.

### `normal_quantile`

**In plain words:** Tells you which value has a given share of the normal values below it. It is the opposite of `normal_cdf`.
- **Call:**

```c
int32_t rm_gum_normal_quantile(double p, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_normal_quantile_f32(float p, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` | none | The coverage probability. | Finite, strictly between 0 and 1. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The value, in standard deviations, with no unit.
- **Errors:** The status is not 0 when `p` is not finite, or is 0 or 1 or outside that range. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double out = 0;
int32_t status = rm_gum_normal_quantile(0.975, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 1.95996398454005
```

- **Method:** It inverts the normal distribution function with a rational approximation and a refinement step.

### `student_t_cdf`

**In plain words:** Tells you how likely it is that a Student t value is at or below a given number. Use it when you have little data.
- **Call:**

```c
int32_t rm_gum_student_t_cdf(double t, double nu, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_student_t_cdf_f32(float t, float nu, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `double` | none | The t value. | Finite. |
| `nu` | `double` | none | The degrees of freedom. | Greater than 0. Infinity is allowed. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The cumulative probability, from 0 to 1.
- **Errors:** The status is not 0 when `t` is NaN, `nu` is not finite, `nu` is zero or negative, or the calculation does not converge. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double out = 0;
int32_t status = rm_gum_student_t_cdf(2, 10, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.96330598261463
```

- **Method:** It uses the regularized incomplete beta function.

### `student_t_quantile`

**In plain words:** Tells you which Student t value has a given share of the values below it. It is the opposite of `student_t_cdf`.
- **Call:**

```c
int32_t rm_gum_student_t_quantile(double p, double nu, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_student_t_quantile_f32(float p, float nu, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` | none | The coverage probability. | Finite, strictly between 0 and 1. |
| `nu` | `double` | none | The degrees of freedom. | Greater than 0. Infinity is allowed. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The t value, with no unit.
- **Errors:** The status is not 0 when `p` is outside 0 to 1, `nu` is not finite or is not positive, or the calculation does not converge. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double out = 0;
int32_t status = rm_gum_student_t_quantile(0.975, 10, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 2.22813885198627
```

- **Method:** It searches for the value whose cumulative probability equals `p`.

### `coverage_factor`

**In plain words:** Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. Use 0.95 for the usual range of 95 in 100.
- **Call:**

```c
int32_t rm_gum_coverage_factor(double p, double nu, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_coverage_factor_f32(float p, float nu, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` | none | The coverage probability. | Finite, strictly between 0 and 1. |
| `nu` | `double` | none | The degrees of freedom. | Greater than 0. Infinity is allowed. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The coverage factor k, with no unit.
- **Errors:** The status is not 0 when `p` is outside 0 to 1 or is not finite, `nu` is NaN or is not positive, or the calculation does not converge. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double out = 0;
int32_t status = rm_gum_coverage_factor(0.95, 10, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 2.22813885198627
```

- **Method:** It takes the quantile of the Student t distribution, or of the normal distribution for infinite `nu`, for a symmetric range.

### `expanded_uncertainty`

**In plain words:** Tells you the wide range around your result that holds the true value with the chance you want. It is the number that you report with a result.
- **Call:**

```c
int32_t rm_gum_expanded_uncertainty(double u_c, double p, double nu, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_expanded_uncertainty_f32(float u_c, float p, float nu, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u_c` | `double` | unit of the result | The combined standard uncertainty. | Finite, 0 or more. |
| `p` | `double` | none | The coverage probability. | Finite, strictly between 0 and 1. |
| `nu` | `double` | none | The degrees of freedom. | Greater than 0. Infinity is allowed. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The expanded uncertainty, in the unit of the result.
- **Errors:** The status is not 0 when `u_c` is negative or not finite, `p` is outside 0 to 1, or `nu` is NaN or not positive. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double out = 0;
int32_t status = rm_gum_expanded_uncertainty(0.5, 0.95, 10, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 1.11406942599314
```

- **Method:** It multiplies `u_c` by the coverage factor.

### `coverage_probability`

**In plain words:** Tells you how likely it is that the true value is inside a range of a given width. It is the opposite of `coverage_factor`.
- **Call:**

```c
int32_t rm_gum_coverage_probability(double k, double nu, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_coverage_probability_f32(float k, float nu, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` | none | The coverage factor. | Finite, 0 or more. |
| `nu` | `double` | none | The degrees of freedom. | Greater than 0. Infinity is allowed. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The coverage probability, from 0 to 1. A `k` of infinity gives 1.
- **Errors:** The status is not 0 when `k` is negative or NaN, or `nu` is NaN or not positive. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double out = 0;
int32_t status = rm_gum_coverage_probability(2, 10, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.92661196522926
```

- **Method:** It takes the probability that a Student t value, or a normal value, lies between minus `k` and `k`.

### `uncertainty_budget`

**In plain words:** Does the whole job in one call. It finds the result, its uncertainty and the range to report. Use it when you want one answer and not each step.
- **Call:**

```c
int32_t rm_gum_uncertainty_budget(rm_gum_taylor_fn model, void *model_ctx, const double *x, size_t x_len, const double *u, size_t u_len, const double *nu, size_t nu_len, const double *r, size_t r_len, double p, double *c, size_t c_len, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_uncertainty_budget_f32(rm_gum_taylor_fn_f32 model, void *model_ctx, const float *x, size_t x_len, const float *u, size_t u_len, const float *nu, size_t nu_len, const float *r, size_t r_len, float p, float *c, size_t c_len, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `rm_gum_taylor_fn` | none | The model. In JavaScript, a number: 0 sums the inputs, 1 multiplies them, 2 sums their squares. | One of 0, 1, 2. |
| `model_ctx` | `void *` | none | model_ctx | See the plain words above. |
| `x` | `const double *` | unit of each input | The input values. | Finite. At least one value. Not null. The length is the next argument. |
| `u` | `const double *` | unit of each input | The standard uncertainties. | Finite, 0 or more. Same length as `c`. Not null. The length is the next argument. |
| `nu` | `const double *` | none | The degrees of freedom. | Greater than 0. Infinity is allowed. Not null. The length is the next argument. |
| `r` | `const double *` | none | The correlation matrix, row by row. | Square, symmetric, from -1 to 1. Not null. The length is the next argument. |
| `p` | `double` | none | The coverage probability. | Finite, strictly between 0 and 1. |
| `c` | `double *` | result unit per input unit | The sensitivity coefficients. | Finite. At least one value. Not null. The length is the next argument. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: A budget with the result `y`, the combined standard uncertainty, the effective degrees of freedom, the coverage factor and the expanded uncertainty.
- **Errors:** The status is not 0 when any step below it fails, or when you give a correlation matrix and a finite degrees-of-freedom value. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:** The full program in the Quick start and in `capi/examples/example.c` (see Technical notes) shows a call with a callback or with caller buffers.

- **Method:** It runs the sensitivity, combination, degrees-of-freedom and coverage steps in this order.

### `uniform_open`

**In plain words:** Turns random bits into a random number between 0 and 1. The number is never exactly 0 and never exactly 1.
- **Call:**

```c
int32_t rm_gum_uniform_open(uint64_t bits, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_uniform_open_f32(uint64_t bits, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `bits` | `uint64_t` | none | 64 random bits. | Any value. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: A number strictly between 0 and 1, with no unit.
- **Errors:** The status is not 0 when it never fails. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double out = 0;
int32_t status = rm_gum_uniform_open(1, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 1.11022302462516e-16
```

- **Method:** It uses the top bits of the integer and adds one half, so that the value is exact.

### `sample`

**In plain words:** Draws one random value from a distribution that you describe. Use it to try one possible value of an input.
- **Call:**

```c
int32_t rm_gum_sample(const rm_gum_distribution *distribution, rm_gum_random_fn rng, void *rng_ctx, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_sample_f32(const rm_gum_distribution_f32 *distribution, rm_gum_random_fn rng, void *rng_ctx, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distribution` | `const rm_gum_distribution *` | none | distribution | See the plain words above. Not null. The length is the next argument. |
| `rng` | `rm_gum_random_fn` | none | rng | See the plain words above. |
| `rng_ctx` | `void *` | none | rng_ctx | See the plain words above. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: One random value, in the unit of the quantity.
- **Errors:** The status is not 0 when a number is not finite, a standard deviation or scale is negative, `upper` is not greater than `lower`, the mode is outside the bounds, the degrees of freedom are not positive, or a gamma draw does not converge. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:** The full program in the Quick start and in `capi/examples/example.c` (see Technical notes) shows a call with a callback or with caller buffers.

- **Method:** It uses the Box-Muller method for the normal distribution and the Marsaglia-Tsang method for the gamma draw of the Student t distribution.

### `mc_summary`

**In plain words:** Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. Use it when you ran the trials yourself.
- **Call:**

```c
int32_t rm_gum_mc_summary(double *values, size_t values_len, double p, rm_gum_mc_summary_values *out, rm_gum_error_detail *detail);
int32_t rm_gum_mc_summary_f32(float *values, size_t values_len, float p, rm_gum_mc_summary_values_f32 *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `double *` | unit of the result | The model values of all trials. The function sorts them in place. | Finite. Enough values for `p`. Not null. The length is the next argument. |
| `p` | `double` | none | The coverage probability. | Finite, strictly between 0 and 1. |
| `out` | `rm_gum_mc_summary_values *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The mean, the standard uncertainty, and the ends of the symmetric range and of the shortest range. The type is `rm_gum_mc_summary_values`. Other results go to the buffers that you pass.
- **Errors:** The status is not 0 when a value is not finite, `p` is outside 0 to 1, or the list is too short for `p`. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double values[100];
for (int i = 0; i < 100; i++) values[i] = i / 99.0;
rm_gum_mc_summary_values out;
int32_t status = rm_gum_mc_summary(values, 100, 0.95, &out, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", status, out.mean, out.standard_uncertainty, out.symmetric_low, out.symmetric_high);
```

```text
0 0.5 0.293045373493758 0.0202020202020202 0.97979797979798
```

- **Method:** It sorts the values, finds the mean and standard deviation, and reads the range ends from the sorted list.

### `monte_carlo_fixed`

**In plain words:** Finds the uncertainty of a result by trying a fixed number of random inputs. Use it when the simple method does not fit your model.
- **Call:**

```c
int32_t rm_gum_monte_carlo_fixed(rm_gum_model_fn model, void *model_ctx, const rm_gum_distribution *inputs, size_t inputs_len, rm_gum_random_fn rng, void *rng_ctx, double p, double *x, size_t x_len, double *values, size_t values_len, rm_gum_mc_summary_values *out, rm_gum_error_detail *detail);
int32_t rm_gum_monte_carlo_fixed_f32(rm_gum_model_fn_f32 model, void *model_ctx, const rm_gum_distribution_f32 *inputs, size_t inputs_len, rm_gum_random_fn rng, void *rng_ctx, float p, float *x, size_t x_len, float *values, size_t values_len, rm_gum_mc_summary_values_f32 *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `rm_gum_model_fn` | none | The model. In JavaScript, a number: 0 sums the inputs, 1 multiplies them, 2 sums their squares. | One of 0, 1, 2. |
| `model_ctx` | `void *` | none | model_ctx | See the plain words above. |
| `inputs` | `const rm_gum_distribution *` | none | inputs | See the plain words above. Not null. The length is the next argument. |
| `rng` | `rm_gum_random_fn` | none | rng | See the plain words above. |
| `rng_ctx` | `void *` | none | rng_ctx | See the plain words above. |
| `p` | `double` | none | The coverage probability. | Finite, strictly between 0 and 1. |
| `x` | `double *` | unit of each input | The input values. | Finite. At least one value. Not null. The length is the next argument. |
| `values` | `double *` | unit of the result | The values. | Finite. Enough values for the chosen `p`. Not null. The length is the next argument. |
| `out` | `rm_gum_mc_summary_values *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: A summary with the mean, the standard uncertainty and the ranges, in the unit of the result. The type is `rm_gum_mc_summary_values`. Other results go to the buffers that you pass.
- **Errors:** The status is not 0 when `inputs` is empty, a list has the wrong length, `p` is outside 0 to 1, a distribution is not valid, the model gives a value that is not finite, or `values` is too short for `p`. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:** The full program in the Quick start and in `capi/examples/example.c` (see Technical notes) shows a call with a callback or with caller buffers.

- **Method:** It draws each input, runs the model, and summarises all values with `mc_summary`.

### `monte_carlo_adaptive`

**In plain words:** Finds the uncertainty by trying batches of random inputs until the answer is stable. Use it when you do not know how many trials you need.
- **Call:**

```c
int32_t rm_gum_monte_carlo_adaptive(rm_gum_model_fn model, void *model_ctx, const rm_gum_distribution *inputs, size_t inputs_len, rm_gum_random_fn rng, void *rng_ctx, double p, uint32_t significant_digits, double *x, size_t x_len, double *values, size_t values_len, rm_gum_mc_result *out, rm_gum_error_detail *detail);
int32_t rm_gum_monte_carlo_adaptive_f32(rm_gum_model_fn_f32 model, void *model_ctx, const rm_gum_distribution_f32 *inputs, size_t inputs_len, rm_gum_random_fn rng, void *rng_ctx, float p, uint32_t significant_digits, float *x, size_t x_len, float *values, size_t values_len, rm_gum_mc_result_f32 *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `rm_gum_model_fn` | none | The model. In JavaScript, a number: 0 sums the inputs, 1 multiplies them, 2 sums their squares. | One of 0, 1, 2. |
| `model_ctx` | `void *` | none | model_ctx | See the plain words above. |
| `inputs` | `const rm_gum_distribution *` | none | inputs | See the plain words above. Not null. The length is the next argument. |
| `rng` | `rm_gum_random_fn` | none | rng | See the plain words above. |
| `rng_ctx` | `void *` | none | rng_ctx | See the plain words above. |
| `p` | `double` | none | The coverage probability. | Finite, strictly between 0 and 1. |
| `significant_digits` | `uint32_t` | digits | How many digits must be stable. | From 1 to 15 (1 to 6 for `gum_validation`). |
| `x` | `double *` | unit of each input | The input values. | Finite. At least one value. Not null. The length is the next argument. |
| `values` | `double *` | unit of the result | The values. | Finite. Enough values for the chosen `p`. Not null. The length is the next argument. |
| `out` | `rm_gum_mc_result *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The summary, the number of trials, the number of batches and the numerical tolerance. The type is `rm_gum_mc_result`. Other results go to the buffers that you pass.
- **Errors:** The status is not 0 when `inputs` is empty, a list has the wrong length, `p` is outside 0 to 1, `significant_digits` is outside 1 to 15, a distribution is not valid, the model gives a value that is not finite, or `values` is too short to reach the stable answer. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:** The full program in the Quick start and in `capi/examples/example.c` (see Technical notes) shows a call with a callback or with caller buffers.

- **Method:** It adds batches of 10,000 trials and stops when the results agree to the digits you asked for.

### `type_a_evaluation`

**In plain words:** Finds the mean of repeated readings and the uncertainty of that mean. Use it when you measured the same thing many times.
- **Call:**

```c
int32_t rm_gum_type_a_evaluation(const double *values, size_t values_len, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_type_a_evaluation_f32(const float *values, size_t values_len, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `const double *` | unit of the result | The values. | Finite. Enough values for the chosen `p`. Not null. The length is the next argument. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The mean, the standard deviation, the standard uncertainty of the mean and the degrees of freedom. The type is `double`. Other results go to the buffers that you pass.
- **Errors:** The status is not 0 when an invalid input names `values` for fewer than two observations, nonfinite entries, or a count above `u32::MAX`. Nonfinite arithmetic gives no value. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double values[] = {9.8, 10.1, 10.0, 9.9, 10.2};
double out[4];
int32_t status = rm_gum_type_a_evaluation(values, 5, out, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", status, out[0], out[1], out[2], out[3]);
```

```text
0 10 0.158113883008418 0.0707106781186545 4
```

- **Method:** Evaluate repeated observations with compensated mean and squared-deviation sums.

### `type_a_covariance_of_means`

**In plain words:** Tells you how two sets of repeated readings vary together. Use it when you read two quantities at the same times.
- **Call:**

```c
int32_t rm_gum_type_a_covariance_of_means(const double *x, size_t x_len, const double *y, size_t y_len, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_type_a_covariance_of_means_f32(const float *x, size_t x_len, const float *y, size_t y_len, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | unit of the readings | The readings. | Finite. At least 2 values. Same length for `x` and `y`. Not null. The length is the next argument. |
| `y` | `const double *` | unit of the readings | The readings. | Finite. At least 2 values. Same length for `x` and `y`. Not null. The length is the next argument. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The covariance of the two means, in the product of the two units. The type is `double`. Other results go to the buffers that you pass.
- **Errors:** The status is not 0 when an invalid input names `x` for its count or nonfinite entries, then `y` for a different length or nonfinite entries. Nonfinite arithmetic gives no value. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double x[] = {1, 2, 3, 4};
double y[] = {2, 4, 5, 9};
double out = 0;
int32_t status = rm_gum_type_a_covariance_of_means(x, 4, y, 4, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.916666666666667
```

- **Method:** Covariance of the means of paired observations, in the product of their units.

### `type_a_correlation`

**In plain words:** Tells you how strongly two sets of repeated readings are linked, as one number from -1 to 1.
- **Call:**

```c
int32_t rm_gum_type_a_correlation(const double *x, size_t x_len, const double *y, size_t y_len, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_type_a_correlation_f32(const float *x, size_t x_len, const float *y, size_t y_len, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *` | unit of the readings | The readings. | Finite. At least 2 values. Same length for `x` and `y`. Not null. The length is the next argument. |
| `y` | `const double *` | unit of the readings | The readings. | Finite. At least 2 values. Same length for `x` and `y`. Not null. The length is the next argument. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The correlation, with no unit. The type is `double`. Other results go to the buffers that you pass.
- **Errors:** The status is not 0 when Inputs are checked in order, as for `type_a_covariance_of_means`. A zero uncertainty or nonfinite arithmetic gives no value. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double x[] = {1, 2, 3, 4};
double y[] = {2, 4, 5, 9};
double out = 0;
int32_t status = rm_gum_type_a_correlation(x, 4, y, 4, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.964763821237732
```

- **Method:** Dimensionless correlation of the means of paired observations.

### `type_b_rectangular`

**In plain words:** Turns the limits of a device, such as "plus or minus 1", into a standard uncertainty. Use it when every value inside the limits is equally likely.
- **Call:**

```c
int32_t rm_gum_type_b_rectangular(double half_width, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_type_b_rectangular_f32(float half_width, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | `double` | unit of the quantity | The half width of the limits. | Finite, 0 or more. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The standard uncertainty, in the unit of the quantity.
- **Errors:** The status is not 0 when an invalid input names `"half_width"` for a nonfinite or negative width. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double out = 0;
int32_t status = rm_gum_type_b_rectangular(1, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.577350269189626
```

- **Method:** Standard uncertainty of rectangular bounds: `a / sqrt(3)`.

### `type_b_triangular`

**In plain words:** Turns limits into a standard uncertainty when values near the middle are most likely.
- **Call:**

```c
int32_t rm_gum_type_b_triangular(double half_width, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_type_b_triangular_f32(float half_width, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | `double` | unit of the quantity | The half width of the limits. | Finite, 0 or more. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The standard uncertainty, in the unit of the quantity.
- **Errors:** The status is not 0 when an invalid input names `"half_width"` for a nonfinite or negative width. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double out = 0;
int32_t status = rm_gum_type_b_triangular(1, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.408248290463863
```

- **Method:** Standard uncertainty of symmetric triangular bounds: `a / sqrt(6)`.

### `type_b_arcsine`

**In plain words:** Turns limits into a standard uncertainty when values near the two ends are most likely. A value that swings up and down, like a room temperature, can do this.
- **Call:**

```c
int32_t rm_gum_type_b_arcsine(double half_width, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_type_b_arcsine_f32(float half_width, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | `double` | unit of the quantity | The half width of the limits. | Finite, 0 or more. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The standard uncertainty, in the unit of the quantity.
- **Errors:** The status is not 0 when an invalid input names `"half_width"` for a nonfinite or negative width. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double out = 0;
int32_t status = rm_gum_type_b_arcsine(1, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.707106781186547
```

- **Method:** Standard uncertainty of symmetric arcsine bounds: `a / sqrt(2)`.

### `type_b_trapezoidal`

**In plain words:** Turns limits into a standard uncertainty for a trapezoid-shaped spread. It lies between the rectangular and the triangular case.
- **Call:**

```c
int32_t rm_gum_type_b_trapezoidal(double half_width, double beta, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_type_b_trapezoidal_f32(float half_width, float beta, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | `double` | unit of the quantity | The half width of the limits. | Finite, 0 or more. |
| `beta` | `double` | none | The ratio of the top width to the base width. | From 0 to 1. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The standard uncertainty, in the unit of the quantity.
- **Errors:** The status is not 0 when an invalid input names `"half_width"` for a nonfinite or negative width, then `"beta"` for a nonfinite ratio or one outside `[0, 1]`. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double out = 0;
int32_t status = rm_gum_type_b_trapezoidal(1, 0.5, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.456435464587638
```

- **Method:** Standard uncertainty of symmetric trapezoidal bounds: `a sqrt((1 + beta^2)/6)`.

### `type_b_curvilinear_trapezoidal`

**In plain words:** Turns limits into a standard uncertainty when the limits themselves are not exactly known (a curved trapezoid).
- **Call:**

```c
int32_t rm_gum_type_b_curvilinear_trapezoidal(double half_width, double d, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_type_b_curvilinear_trapezoidal_f32(float half_width, float d, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | `double` | unit of the quantity | The half width of the limits. | Finite, 0 or more. |
| `d` | `double` | unit of the quantity | The uncertainty of the limits. | Finite, 0 or more. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The standard uncertainty, in the unit of the quantity.
- **Errors:** The status is not 0 when an invalid input names `"half_width"` for a nonfinite or negative width, then `"d"` for a nonfinite value or one outside `[0, half_width]`. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double out = 0;
int32_t status = rm_gum_type_b_curvilinear_trapezoidal(1, 0.1, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.578311719096582
```

- **Method:** Standard uncertainty for a rectangular density whose half-width is uniform in `[a - d, a + d]`: `sqrt(a^2/3 + d^2/9)`.

### `uncertainty_contributions`

**In plain words:** Shows how much each input adds to the uncertainty of the result.
- **Call:**

```c
int32_t rm_gum_uncertainty_contributions(const double *c, size_t c_len, const double *u, size_t u_len, double *contributions, size_t contributions_len, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_uncertainty_contributions_f32(const float *c, size_t c_len, const float *u, size_t u_len, float *contributions, size_t contributions_len, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `const double *` | result unit per input unit | The sensitivity coefficients. | Finite. At least one value. Not null. The length is the next argument. |
| `u` | `const double *` | unit of each input | The standard uncertainties. | Finite, 0 or more. Same length as `c`. Not null. The length is the next argument. |
| `contributions` | `double *` | none | contributions | See the plain words above. Not null. The length is the next argument. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The combined standard uncertainty, and the contribution of each input in the unit of the result.
- **Errors:** The status is not 0 when an invalid input: empty/nonfinite `c`, mismatched/invalid `u`, then mismatched `out`. Require finite nonnegative `u`. no value: nonfinite contribution or result. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double c[] = {3, 4};
double u[] = {1, 1};
double contributions[2];
double out = 0;
int32_t status = rm_gum_uncertainty_contributions(c, 2, u, 2, contributions, 2, &out, NULL);
printf("%d %.15g %.15g %.15g\n", status, out, contributions[0], contributions[1]);
```

```text
0 5 3 4
```

- **Method:** Writes `out[i] = |c[i]| u[i]` and returns the combined standard uncertainty.

### `contribution_shares`

**In plain words:** Shows what share of the total variance each input causes. The shares add up to 1.
- **Call:**

```c
int32_t rm_gum_contribution_shares(const double *c, size_t c_len, const double *u, size_t u_len, double *contributions, size_t contributions_len, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_contribution_shares_f32(const float *c, size_t c_len, const float *u, size_t u_len, float *contributions, size_t contributions_len, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `const double *` | result unit per input unit | The sensitivity coefficients. | Finite. At least one value. Not null. The length is the next argument. |
| `u` | `const double *` | unit of each input | The standard uncertainties. | Finite, 0 or more. Same length as `c`. Not null. The length is the next argument. |
| `contributions` | `double *` | none | contributions | See the plain words above. Not null. The length is the next argument. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The combined standard uncertainty, and the share of each input, with no unit.
- **Errors:** The status is not 0 when As `uncertainty_contributions`; zero combined uncertainty also gives no value. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double c[] = {3, 4};
double u[] = {1, 1};
double shares[2];
double out = 0;
int32_t status = rm_gum_contribution_shares(c, 2, u, 2, shares, 2, &out, NULL);
printf("%d %.15g %.15g %.15g\n", status, out, shares[0], shares[1]);
```

```text
0 5 0.36 0.64
```

- **Method:** Writes the independent variance shares `(a[i]/m)^2 / sum (a[j]/m)^2`.

### `relative_uncertainty_power_model`

**In plain words:** Finds the relative uncertainty of a result that is a product of inputs, each raised to a power. A relative uncertainty is the uncertainty divided by the value.
- **Call:**

```c
int32_t rm_gum_relative_uncertainty_power_model(const double *p, size_t p_len, const double *x, size_t x_len, const double *u, size_t u_len, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_relative_uncertainty_power_model_f32(const float *p, size_t p_len, const float *x, size_t x_len, const float *u, size_t u_len, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `const double *` | none | The power of each input. | Finite. Not null. The length is the next argument. |
| `x` | `const double *` | unit of each input | The input values. | Finite, not 0. Not null. The length is the next argument. |
| `u` | `const double *` | unit of each input | The standard uncertainties. | Finite, 0 or more. Not null. The length is the next argument. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The relative uncertainty, with no unit.
- **Errors:** The status is not 0 when an invalid input: empty/nonfinite `p`, mismatched/nonfinite/zero `x`, then invalid `u`. Require matching finite nonnegative `u`. no value: nonfinite term or result. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double p[] = {1, 2};
double x[] = {2, 3};
double u[] = {0.1, 0.1};
double out = 0;
int32_t status = rm_gum_relative_uncertainty_power_model(p, 2, x, 2, u, 2, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.0833333333333333
```

- **Method:** Relative combined uncertainty `sqrt(sum (p[i] u[i] / x[i])^2)` of a power model.

### `output_covariance`

**In plain words:** Finds how several results vary together when they share the same inputs.
- **Call:**

```c
int32_t rm_gum_output_covariance(const double *c, size_t c_len, size_t m, const double *v, size_t v_len, double *covariance, size_t covariance_len, uint32_t *out, rm_gum_error_detail *detail);
int32_t rm_gum_output_covariance_f32(const float *c, size_t c_len, size_t m, const float *v, size_t v_len, float *covariance, size_t covariance_len, uint32_t *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `const double *` | result unit per input unit | The sensitivity coefficients. | Finite. At least one value. Not null. The length is the next argument. |
| `m` | `size_t` | count | The number of outputs. | 1 or more. |
| `v` | `const double *` | products of input units | The covariance matrix, row by row. | Square, symmetric, not negative. Not null. The length is the next argument. |
| `covariance` | `double *` | products of output units | The covariance matrix of the outputs. | Square, symmetric. Not null. The length is the next argument. |
| `out` | `uint32_t *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The covariance matrix of the outputs, row by row, in the products of the output units. The type is `uint32_t`. Other results go to the buffers that you pass.
- **Errors:** The status is not 0 when an invalid input for zero `m`, empty, nonrectangular or nonfinite `c`, invalid `v` (as in `combined_standard_uncertainty_covariance`), or an `out` length other than `m * m`, checked in that order. no value for a negative variance beyond G6 rounding tolerance or a nonfinite result. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:** The full program in the Quick start and in `capi/examples/example.c` (see Technical notes) shows a call with a callback or with caller buffers.

- **Method:** Compute `out = c v c^T` in row-major order (`c` is `m x n`). Uses scaled nested sums, G6 diagonals, and bitwise symmetric output.

### `output_correlation`

**In plain words:** Turns the covariance matrix of several results into a correlation matrix.
- **Call:**

```c
int32_t rm_gum_output_correlation(const double *u_y, size_t u_y_len, size_t m, double *correlation, size_t correlation_len, uint32_t *out, rm_gum_error_detail *detail);
int32_t rm_gum_output_correlation_f32(const float *u_y, size_t u_y_len, size_t m, float *correlation, size_t correlation_len, uint32_t *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u_y` | `const double *` | products of output units | The covariance matrix of the outputs, row by row. | Square, symmetric, m by m. Not null. The length is the next argument. |
| `m` | `size_t` | count | The number of outputs. | 1 or more. |
| `correlation` | `double *` | none | correlation | See the plain words above. Not null. The length is the next argument. |
| `out` | `uint32_t *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The correlation matrix of the outputs, with no unit. The type is `uint32_t`. Other results go to the buffers that you pass.
- **Errors:** The status is not 0 when an invalid input for zero `m`, a wrong-sized, nonfinite or asymmetric `u_y`, or a wrong-sized `out`, in that order. no value for any nonpositive diagonal or a nonfinite correlation. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:** The full program in the Quick start and in `capi/examples/example.c` (see Technical notes) shows a call with a callback or with caller buffers.

- **Method:** Convert row-major `m x m` covariance to bitwise symmetric correlation. Divide by the larger standard uncertainty first; the diagonal is exactly one.

### `coverage_factor_trapezoidal`

**In plain words:** Finds the coverage factor for a result with a trapezoid-shaped spread.
- **Call:**

```c
int32_t rm_gum_coverage_factor_trapezoidal(double p, double beta, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_coverage_factor_trapezoidal_f32(float p, float beta, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` | none | The coverage probability. | Finite, strictly between 0 and 1. |
| `beta` | `double` | none | The ratio of the top width to the base width. | From 0 to 1. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The coverage factor, with no unit.
- **Errors:** The status is not 0 when Returns an invalid input for nonfinite `p` or `p` outside `(0, 1)`, then for nonfinite `beta` or `beta` outside `[0, 1]`, with that argument's name. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double out = 0;
int32_t status = rm_gum_coverage_factor_trapezoidal(0.95, 0.5, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 1.76662616130874
```

- **Method:** Coverage factor of a symmetric trapezoid with unit base half-width.

### `coverage_probability_trapezoidal`

**In plain words:** Finds the coverage probability for a given coverage factor when the spread is a trapezoid.
- **Call:**

```c
int32_t rm_gum_coverage_probability_trapezoidal(double k, double beta, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_coverage_probability_trapezoidal_f32(float k, float beta, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` | none | The coverage factor. | Finite, 0 or more. |
| `beta` | `double` | none | The ratio of the top width to the base width. | From 0 to 1. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The coverage probability, with no unit.
- **Errors:** The status is not 0 when Returns an invalid input for NaN or negative `k`, then for nonfinite `beta` or `beta` outside `[0, 1]`, with that argument's name. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double out = 0;
int32_t status = rm_gum_coverage_probability_trapezoidal(2, 0.5, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.989878033356294
```

- **Method:** Central coverage probability of a symmetric trapezoidal output.

### `coverage_factor_arcsine`

**In plain words:** Finds the coverage factor for a result with an arcsine spread.
- **Call:**

```c
int32_t rm_gum_coverage_factor_arcsine(double p, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_coverage_factor_arcsine_f32(float p, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` | none | The coverage probability. | Finite, strictly between 0 and 1. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The coverage factor, with no unit.
- **Errors:** The status is not 0 when Returns an invalid input named `p` for nonfinite `p` or `p` outside `(0, 1)`. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double out = 0;
int32_t status = rm_gum_coverage_factor_arcsine(0.95, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 1.40985401393021
```

- **Method:** Coverage factor `sqrt(2) sin(pi p / 2)` of a symmetric arcsine output.

### `coverage_region_probability`

**In plain words:** Finds the coverage probability of a region around several results at once.
- **Call:**

```c
int32_t rm_gum_coverage_region_probability(double k, uint32_t m, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_coverage_region_probability_f32(float k, uint32_t m, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` | none | The coverage factor. | Finite, 0 or more. |
| `m` | `uint32_t` | count | The number of outputs. | From 1 to 100. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The coverage probability, with no unit.
- **Errors:** The status is not 0 when Returns an invalid input with name `k` or `m`, checked in that order, and no value if the result is not finite. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double out = 0;
int32_t status = rm_gum_coverage_region_probability(2, 2, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.864664716763387
```

- **Method:** The probability `P(chi2_m <= k^2)` that a normal `m`-output vector lies in the hyperellipsoid of coverage factor `k`.

### `coverage_region_factor`

**In plain words:** Finds the coverage factor of a region around several results at once.
- **Call:**

```c
int32_t rm_gum_coverage_region_factor(double p, uint32_t m, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_coverage_region_factor_f32(float p, uint32_t m, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` | none | The coverage probability. | Finite, strictly between 0 and 1. |
| `m` | `uint32_t` | count | The number of outputs. | From 1 to 100. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The coverage factor, with no unit.
- **Errors:** The status is not 0 when Returns an invalid input with name `p` or `m`, checked in that order, no convergence if the search fails within 200 steps, and no value if the result is not finite. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double out = 0;
int32_t status = rm_gum_coverage_region_factor(0.95, 2, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 2.44774683068082
```

- **Method:** The coverage factor `k >= 0` of a hyperellipsoidal region with probability `p` for `m` outputs, so that `P(chi2_m <= k^2) = p`.

### `mc_multivariate_summary`

**In plain words:** Turns the Monte Carlo values of several results into an estimate and a covariance matrix.
- **Call:**

```c
int32_t rm_gum_mc_multivariate_summary(const double *values, size_t values_len, size_t m, double *estimate, size_t estimate_len, double *covariance, size_t covariance_len, uint32_t *out, rm_gum_error_detail *detail);
int32_t rm_gum_mc_multivariate_summary_f32(const float *values, size_t values_len, size_t m, float *estimate, size_t estimate_len, float *covariance, size_t covariance_len, uint32_t *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `const double *` | unit of the result | The values. | Finite. Enough values for the chosen `p`. Not null. The length is the next argument. |
| `m` | `size_t` | count | The number of outputs. | 1 or more. |
| `estimate` | `double *` | unit of each output | The estimate of each output. | Finite. Not null. The length is the next argument. |
| `covariance` | `double *` | products of output units | The covariance matrix of the outputs. | Square, symmetric. Not null. The length is the next argument. |
| `out` | `uint32_t *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The estimate of each output and the covariance matrix of the outputs. The type is `uint32_t`. Other results go to the buffers that you pass.
- **Errors:** The status is not 0 when Checks run in this order; the first failure is returned and names its argument: `values` holds a nonfinite entry (an invalid input, name `values`); `m` is zero or does not divide `values.len()` (name `m`); fewer than two trials or more than `u32::MAX` trials (name `values`); `m * m` overflows (name `m`); `estimate.len() != m` (name `estimate`); `covariance.len() != m * m` (name `covariance`). A nonfinite mean or covariance entry gives no value. On an error the output buffers can hold partial results. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:** The full program in the Quick start and in `capi/examples/example.c` (see Technical notes) shows a call with a callback or with caller buffers.

- **Method:** Estimates and unbiased covariance of row-major Monte Carlo output trials.

### `mc_coverage_region_factor`

**In plain words:** Finds the coverage factor of a region around several results from Monte Carlo values.
- **Call:**

```c
int32_t rm_gum_mc_coverage_region_factor(const double *values, size_t values_len, size_t m, const double *estimate, size_t estimate_len, const double *covariance, size_t covariance_len, double p, double *work, size_t work_len, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_mc_coverage_region_factor_f32(const float *values, size_t values_len, size_t m, const float *estimate, size_t estimate_len, const float *covariance, size_t covariance_len, float p, float *work, size_t work_len, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `const double *` | unit of the result | The values. | Finite. Enough values for the chosen `p`. Not null. The length is the next argument. |
| `m` | `size_t` | count | The number of outputs. | 1 or more. |
| `estimate` | `const double *` | unit of each output | The estimate of each output. | Finite. Not null. The length is the next argument. |
| `covariance` | `const double *` | products of output units | The covariance matrix of the outputs. | Square, symmetric. Not null. The length is the next argument. |
| `p` | `double` | none | The coverage probability. | Finite, strictly between 0 and 1. |
| `work` | `double *` | none | work | See the plain words above. Not null. The length is the next argument. |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The coverage factor, with no unit.
- **Errors:** The status is not 0 when Checks run in this order; the first failure is returned and names its argument: `values` holds a nonfinite entry (an invalid input, name `values`); `m` is zero or does not divide `values.len()` (name `m`); fewer than two trials or more than `u32::MAX` trials (name `values`); `m * m` overflows (name `m`); `estimate.len() != m` (name `estimate`); `estimate` holds a nonfinite entry (name `estimate`); `covariance.len() != m * m` (name `covariance`); `covariance` holds a nonfinite entry (name `covariance`); `p` is not finite or not in `(0, 1)` (name `p`); the `work` length overflows or is not `m * m + values.len() / m` (name `work`); the rank `floor(p M + 1/2)` is zero (name `values`). The function does not check that `covariance` is symmetric: it reads only the lower triangle and the diagonal. A nonpositive Cholesky pivot or a nonfinite intermediate or result gives no value. On an error `work` can hold partial results. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:** The full program in the Quick start and in `capi/examples/example.c` (see Technical notes) shows a call with a callback or with caller buffers.

- **Method:** Empirical hyperellipsoidal coverage factor, dimensionless.

### `monte_carlo_fixed_correlated`

**In plain words:** Finds the uncertainty by trying a fixed number of random inputs that are linked to each other. The inputs follow a normal spread with a covariance matrix.
- **Call:**

```c
int32_t rm_gum_monte_carlo_fixed_correlated(rm_gum_model_fn model, void *model_ctx, const double *mean, size_t mean_len, const double *v, size_t v_len, rm_gum_random_fn rng, void *rng_ctx, double p, double *work, size_t work_len, double *values, size_t values_len, rm_gum_mc_summary_values *out, rm_gum_error_detail *detail);
int32_t rm_gum_monte_carlo_fixed_correlated_f32(rm_gum_model_fn_f32 model, void *model_ctx, const float *mean, size_t mean_len, const float *v, size_t v_len, rm_gum_random_fn rng, void *rng_ctx, float p, float *work, size_t work_len, float *values, size_t values_len, rm_gum_mc_summary_values_f32 *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `rm_gum_model_fn` | none | The model. In JavaScript, a number: 0 sums the inputs, 1 multiplies them, 2 sums their squares. | One of 0, 1, 2. |
| `model_ctx` | `void *` | none | model_ctx | See the plain words above. |
| `mean` | `const double *` | unit of each input | The mean of each input. | Finite. Not null. The length is the next argument. |
| `v` | `const double *` | products of input units | The covariance matrix, row by row. | Square, symmetric, not negative. Not null. The length is the next argument. |
| `rng` | `rm_gum_random_fn` | none | rng | See the plain words above. |
| `rng_ctx` | `void *` | none | rng_ctx | See the plain words above. |
| `p` | `double` | none | The coverage probability. | Finite, strictly between 0 and 1. |
| `work` | `double *` | none | work | See the plain words above. Not null. The length is the next argument. |
| `values` | `double *` | unit of the result | The values. | Finite. Enough values for the chosen `p`. Not null. The length is the next argument. |
| `out` | `rm_gum_mc_summary_values *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: A summary with the mean, the standard uncertainty and the ranges, in the unit of the result. The type is `rm_gum_mc_summary_values`. Other results go to the buffers that you pass.
- **Errors:** The status is not 0 when Returns an invalid input for an empty or nonfinite `mean`, a `v` of the wrong length, nonfinite, not symmetric or with a negative diagonal, an invalid `p`, a short `work`, or too few values for the summary. A matrix that is not positive semidefinite (a pivot below `-n eps max v_ii`) and nonfinite model results give no value. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:** The full program in the Quick start and in `capi/examples/example.c` (see Technical notes) shows a call with a callback or with caller buffers.

- **Method:** Propagates normal inputs with covariance matrix `v` (multivariate normal by a Cholesky factor) through `model` for `values.len()` trials.

### `gum_validation`

**In plain words:** Checks if the simple GUM range agrees with the Monte Carlo range for the same result.
- **Call:**

```c
int32_t rm_gum_gum_validation(double y, double u_expanded, double low, double high, double u_mc, uint32_t significant_digits, double *out, rm_gum_error_detail *detail);
int32_t rm_gum_gum_validation_f32(float y, float u_expanded, float low, float high, float u_mc, uint32_t significant_digits, float *out, rm_gum_error_detail *detail);
```

  The `_f32` form uses `float` and gives a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | `double` | unit of the result | The result value. | Finite. |
| `u_expanded` | `double` | unit of the result | The expanded uncertainty of the GUM method. | Finite, 0 or more. |
| `low` | `double` | unit of the result | The low end of the Monte Carlo range. | Finite. |
| `high` | `double` | unit of the result | The high end of the Monte Carlo range. | Finite, not below `low`. |
| `u_mc` | `double` | unit of the result | The standard uncertainty of the Monte Carlo method. | Finite, greater than 0. |
| `significant_digits` | `uint32_t` | digits | How many digits must be stable. | From 1 to 15 (1 to 6 for `gum_validation`). |
| `out` | `double *out` | see Result | Receives the result. | Not null. Written only on success. |
| `detail` | `rm_gum_error_detail *` | none | Receives the error detail. | May be null. The caller owns it. |

  The caller owns all memory. The library keeps no pointer after the call.
- **Result:** The return value is a status: 0 means success. On success, `*out` holds: The two differences of the range ends, the numerical tolerance and `passed`. The type is `double`. Other results go to the buffers that you pass.
- **Errors:** The status is not 0 when First invalid input gives an invalid input: `y`, `low` finite; `u_expanded` finite and nonnegative; `high` finite and >= `low`; `u_mc` finite and positive; `significant_digits` in `1..=6`. Nonfinite differences give no value. A null pointer gives `RM_GUM_NULL_POINTER`. Read the status with `rm_gum_error_kind`, and `detail->field` names the input to correct.
- **Example:**

```c
double out[4];
int32_t status = rm_gum_gum_validation(10.0, 0.5, 9.5, 10.5, 0.25, 2, out, NULL);
printf("%d %.15g %.15g %.15g %.0f\n", status, out[0], out[1], out[2], out[3]);
```

```text
0 0 0 0.005 1
```

- **Method:** Validate a GUM coverage interval by Monte Carlo (JCGM 101, as recalled; text not read). At equal coverage probabilities, compare `y -+ u_expanded` with `[low, high]`. If rounding exact `u_mc` to `significant_digits` gives integer `c` times `10^l`, delta is `10^l / 2`.

## Errors

Every fallible function returns an `int32_t` status. Zero means success.
An error with an argument position is `kind + 256 * (position + 1)`. Positions start at zero.
For such an error, `(status >> 8) - 1` gives the position.
An error with no position returns the kind alone.

| Kind | Constant (`RM_GUM_` prefix) | Name and meaning |
|---|---|---|
| 0 | `OK` | `ok`, success |
| 1 | `INVALID_INPUT` | `invalid_input`, an input is not valid |
| 2 | `NO_VALUE` | `no_value`, no valid result exists |
| 3 | `NO_CONVERGENCE` | `no_convergence`, an iteration or a buffer limit was reached |
| 4 | `NULL_POINTER` | `null_pointer`, a required pointer or callback is null |
| 5 | `PANIC` | `panic`, an internal fault was caught |
| 6 | `UNKNOWN_ERROR` | `unknown_error`, an error that this version does not know |

- `rm_gum_error_kind(status)` gives the kind (the low byte).
- `rm_gum_error_kind_name(status)` gives its name as a static text. Do not free it.
- `rm_gum_version()` gives the library version as a static text. Do not free it.

For more detail, pass a pointer to an `rm_gum_error_detail` as the last argument. Null is allowed and never causes an error.
The caller owns the struct. Each call in progress needs its own struct. On success the whole struct is zero.

| Field | C type | Meaning |
|---|---|---|
| `code` | `int32_t` | The returned status. |
| `set` | `uint32_t` | Which numeric fields are valid: `RM_GUM_DETAIL_EXPECTED` (1), `RM_GUM_DETAIL_FOUND` (2), `RM_GUM_DETAIL_INDEX` (4), `RM_GUM_DETAIL_EXPECTED_VALUE` (8), `RM_GUM_DETAIL_FOUND_VALUE` (16). |
| `expected`, `found`, `index` | `uint64_t` | A count, a found count and the index of the bad element. |
| `expected_value`, `found_value` | `double` | The values that were expected and found. |
| `field` | `char[32]` | The name of the input to correct. |
| `reason` | `char[128]` | The reason, as UTF-8 text with a final zero byte. |

## Number types


The plain functions take `double`; the `_f32` functions take `float` and give `float`.
For example, `rm_gum_normal_cdf_f32(0.0f, &out, NULL)` gives `0.5f`.

The `_ratio` functions take `rm_ratio`, with signed 64-bit `num` and `den` fields.
A zero denominator is an error. A rounded form converts each ratio once to `double` and
returns `double`. An integer that cannot be held exactly in `double` is an error.
An exact form returns a reduced `rm_ratio`; a result outside its fields is an error.
For example, `rm_gum_z_score_ratio((rm_ratio){12,1}, (rm_ratio){10,1},
(rm_ratio){1,2}, &out, NULL)` gives `{4,1}`.

The `_i64` functions take `int64_t` and return the same type as `_ratio`.
`rm_gum_z_score_i64(12, 10, 2, &out, NULL)` gives `{1,1}`.
An `int32_t` fits in these arguments without loss. These forms are needed because C silently
converts an `int64_t` to `double`, including integers above 2^53 that lose a bit.
For instance, `rm_gum_normal_cdf_i64(9007199254740993, &out, NULL)` reports an input error.

[The C number-form list](c-number-forms.tsv) names every indexed function and the
reason for each unavailable form. Pointer, record, array and callback interfaces retain
existing forms: converting their storage needs a separate buffer contract. Functions absent
from the C interface and forms marked `-` in the shared list have no new entry points.
The plain and `float` functions retain their existing signatures and results.


- `rm_gum_<name>` uses `double`. `rm_gum_<name>_f32` uses `float`. Counts are `size_t`. `uint32_t` holds a dimension or a digit count. `uint64_t` holds random bits.
- A list is a pointer and a `size_t` length. A required pointer must not be null, even for an empty list. Matrices are row by row.
- `out`, `detail`, and work and buffer lists must not overlap other arguments. Success writes `*out`. An error keeps it.
- `rm_gum_mc_summary_values` has six number fields: `mean`, `standard_uncertainty`, `symmetric_low`, `symmetric_high`, `shortest_low`, `shortest_high`.
- `rm_gum_mc_result` has `summary`, `uint64_t trials`, `uint64_t batches` and `numerical_tolerance`. The `_f32` structs use `float` fields; the counts stay `uint64_t`.
- `rm_gum_distribution` has `double a, b, c` and `int32_t kind`. Kind 0 `RM_GUM_DIST_NORMAL` (`a` mean, `b` standard deviation); 1 `RECTANGULAR` (`a` lower, `b` upper); 2 `TRIANGULAR` (`a` lower, `b` mode, `c` upper); 3 `ARCSINE` (`a` lower, `b` upper); 4 `STUDENT_T` (`a` mean, `b` scale, `c` degrees of freedom). Fields that a kind does not use are ignored.
- `rm_gum_random_fn` returns 64 random bits from `void *ctx`. You own the source, its seed and its state.
- `rm_gum_model_fn` returns a `double` from `(const double *x, size_t n, void *ctx)`. It must not keep the pointer, and it must not unwind or throw. A null callback is an error. The context may be null.
- `rm_gum_taylor_fn` is the model callback for derivatives. It works on dual or jet coefficients. For `sensitivity_coefficients`, `x` holds `n` pairs of value and derivative, and the callback writes one derivative to its `out`. For `mixed_derivatives`, `x` holds `n` blocks of ten coefficients (1, s, t, s^2, st, t^2, s^3, s^2t, st^2, t^3) and the callback writes the nine that are not constant. The second-order function uses the jet layout and the budget uses the dual layout.
- `RM_GUM_MAX_INPUTS` is 64: the most inputs of one call. For Monte Carlo, `x` has `inputs_len` elements and `values` has room for the trials.
- Callbacks run on the calling thread. The library keeps no state, and it is safe to call from many threads when each call has its own buffers and `detail`.

## Accuracy

The C library has no formulas of its own. It gives each result with the bits of the Rust result.
The tests call every function through the C header and compare every bit of every result with the Rust result.
The largest difference is 0 bits.
The validation report in the repository gives the accuracy of each function against high-precision values.

## Prebuilt archives

Prebuilt archives of the C library are on the [releases page](https://github.com/ricemath/ricemath-gum/releases).
Each archive holds the header, the shared library, the static library and the licence files.
The name of an archive is `ricemath-gum-capi-<version>-<target>.tar.gz`.
On Windows, the name is `ricemath-gum-capi-<version>-<target>.zip`.

These targets are supported:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`
- `aarch64-pc-windows-msvc`

The archives for a fixed processor level have the level at the end of the name,
for example `ricemath-gum-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3.tar.gz`.
Use the normal archive unless you know that you need a level.

| Archive | Targets | Processor |
| --- | --- | --- |
| normal (recommended) | the 6 targets above | any processor of the target |
| `x86-64-v3` | `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` | AVX2, BMI1, BMI2, F16C, FMA, LZCNT, MOVBE |
| `x86-64-v4` | `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` | v3 and AVX-512 F, BW, CD, DQ, VL |

The level builds do not use fused multiply-add, so the results have the same bits as the normal archive.
On Linux, run `/lib64/ld-linux-x86-64.so.2 --help` to see the levels that your processor has.
A program stops on a processor below the level of its archive.
If a runner of the release has no AVX-512, the release text says that the v4 archive was built and not run.

Each release has a file `SHA256SUMS.txt`.
Put the archives and this file in one folder.
Then run `sha256sum -c SHA256SUMS.txt` to check the archives.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-gum/blob/main/CHANGELOG.md).

### Unreleased

- C library: a static and a shared library with a header file, in `f64` and `f32`, C callbacks for models, and optional error details that the caller owns. It is not in a package registry. Build it from a checkout.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-gum/issues).

## Conformity and comparison exports

The header has `rm_gum_conformity_probability`, `rm_gum_nonconformance_probability`, `rm_gum_acceptance_limits`,
`rm_gum_guard_band_simple`, `rm_gum_acceptance_limits_guarded`, `rm_gum_conformity_decision`,
`rm_gum_measurement_capability_index`, `rm_gum_test_uncertainty_ratio`, `rm_gum_consumer_risk`, `rm_gum_producer_risk`,
`rm_gum_en_number`, `rm_gum_zeta_score`, `rm_gum_z_score`, `rm_gum_z_prime_score`, `rm_gum_score_class` (withdrawn: it always returns the status `no value`, see docs/WITHDRAWN.md),
`rm_gum_degree_of_equivalence`, `rm_gum_pairwise_degree_of_equivalence`, `rm_gum_degree_of_equivalence_to_weighted_mean`,
`rm_gum_consistency_chi_square`, `rm_gum_consensus_dersimonian_laird` and `rm_gum_consensus_mandel_paule`,
each with a `_f32` form. An absent tolerance limit is NaN. Rules (0 simple, 1 guard band, 2 minimum probability) and score kinds
(0 En, 1 zeta, 2 z, 3 z prime) are integer codes. Functions with more than one result write them to `out` (two or three numbers).

## Technical notes

`capi/` is a thin layer over the Rust crate. It allocates nothing and keeps no shared state.
The header `capi/include/ricemath_gum.h` is generated by `python3 -I tools/gen_capi.py`. The gate checks it with `--check`. Do not edit it by hand.
For a `no_std` static library, with the target installed, the gate uses:

```sh
cargo rustc --offline --locked -j 2 --release -p ricemath-gum-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
```

That archive is `target/thumbv7em-none-eabihf/release/libricemath_gum_capi.a`. It has a panic handler that spins on this bare-metal target.
The error details struct has 208 bytes on every supported target.
The C bindings for .NET, Java, Perl and Ada use these status codes.

### Full example

[capi/examples/example.c](../capi/examples/example.c) uses caller coefficients,
SplitMix64 with seed 1, and a product model with normal and rectangular inputs.
The gate compiles it against both static and shared libraries and compares both
outputs with the following block.

<!-- expected output of capi/examples/example.c -->
```text
combined_standard_uncertainty: 0.509901951359279
effective_degrees_of_freedom: 10.284323337503
coverage_factor: 2.21981725366741
expanded_uncertainty: 1.13188914930601
monte_carlo_fixed: 19.9579258558221 5.8078261391498 10.4555324919106 29.6068260313873
coverage_factor_f32: 2.22814
normal_quantile: 257 1 invalid_input 0 p
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
