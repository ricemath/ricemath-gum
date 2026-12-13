# ricemath-gum, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#vb)

Every measurement is a little wrong. A ruler, a scale or a sensor never gives the exact value.
This library tells you how wrong a result can be.
You give it the size of the small errors in each measured value and the rule that turns them into a result.
It gives back one number: how far the result can be from the true value.
For example, you measure a box that is 2 m long and 3 m wide, and each side is wrong by about 0.1 m.
The library tells you how wrong the area of 6 square metres can be.
Laboratories, engineers and scientists use it to report results that other people can trust.

This page shows how to call every function from C. The C library is a thin layer over the Rust library. It has no formulas of its own and gives the same bits as the Rust result. The header also works in C++.

## Install

The C library is in no package registry. Build it from a checkout of the repository. You need a Rust toolchain to build it and a C99 compiler to use it. The commands below are tested on Linux.

```sh
cargo build --release -p ricemath-gum-capi
```

This makes the static library `target/release/libricemath_gum_capi.a` and the shared library in the same folder. Compile a C99 program with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_gum_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link and run with the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_gum_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

Include the header with this line: `#include "ricemath_gum.h"`. The header is in `capi/include/` and also works in C++.

## Quick start

### Get a result

```c
#include "ricemath_gum.h"
#include <stdio.h>

int main(void) {
    const double c[] = {1, 2, -1};
    const double u[] = {0.1, 0.2, 0.3};
    double uc;
    int32_t status = rm_gum_combined_standard_uncertainty(c, 3, u, 3, &uc, NULL);
    if (status != 0) {
        printf("error %d\n", status);
        return 1;
    }
    printf("%.15g\n", uc);
    return 0;
}
```

```text
0.509901951359279
```

### Show an error

A function returns a status. Zero means success. Another value is an error. Pass a `rm_gum_error_detail` to read the input name and the cause.

```c
#include "ricemath_gum.h"
#include <stdio.h>

int main(void) {
    double q;
    rm_gum_error_detail detail;
    int32_t status = rm_gum_normal_quantile(1.5, &q, &detail);
    printf("status %d, kind %s, argument %d\n", status, rm_gum_error_kind_name(rm_gum_error_kind(status)), (status >> 8) - 1);
    printf("input %s: %s\n", detail.field, detail.reason);
    return status == 0;
}
```

```text
status 257, kind invalid_input, argument 0
input p: must be finite and strictly between 0 and 1
```

A longer program is [capi/examples/example.c](https://github.com/ricemath/ricemath-gum/blob/main/capi/examples/example.c). It uses caller coefficients, SplitMix64 with seed 1, and a product model with normal and rectangular inputs. Its output is:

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

## Functions

Each function is `rm_gum_<name>` for `double` and `rm_gum_<name>_f32` for `float`. Arguments follow the order of the Rust function. Each list is a pointer followed by its `size_t <name>_len`. Each callback is followed by its `void *` context. Then come `out`, which points to the result, and `detail`, which is optional. The helpers `rm_gum_error_kind`, `rm_gum_error_kind_name` and `rm_gum_version` have no `detail` argument.

Who owns the memory:

- You own every buffer, every context and every `detail`. The library allocates nothing and keeps no state.
- A pointer to a list, `out`, a callback or an input must not be null, even for an empty list. Only a context pointer (`model_ctx`, `rng_ctx`) and `detail` may be null.
- A writable buffer must not overlap another argument.
- Matrices are row-major.
- A function that sorts or fills a work list keeps the changes when it fails. Do not rely on the old content.

The examples use the helper functions below.

<!-- example helpers -->
```c
#include "ricemath_gum.h"
#include <stdio.h>

uint64_t splitmix(void *ctx) {
    uint64_t *state = ctx;
    uint64_t z = (*state += UINT64_C(0x9E3779B97F4A7C15));
    z = (z ^ (z >> 30)) * UINT64_C(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)) * UINT64_C(0x94D049BB133111EB);
    return z ^ (z >> 31);
}

double product(const double *x, size_t n, void *ctx) {
    (void)n; (void)ctx;
    return x[0] * x[1];
}

/* Dual layout: x holds pairs (value, derivative). */
double dual_product(const double *x, size_t n, void *ctx, double *out) {
    (void)n; (void)ctx;
    *out = x[1] * x[2] + x[0] * x[3];
    return x[0] * x[2];
}

/* Jet layout: x holds blocks of ten coefficients; the model adds the inputs. */
double jet_sum(const double *x, size_t n, void *ctx, double *out) {
    double value = 0;
    (void)ctx;
    for (int i = 1; i < 10; i++) { out[i - 1] = 0; }
    for (size_t k = 0; k < n; k++) {
        value += x[10 * k];
        for (int i = 1; i < 10; i++) { out[i - 1] += x[10 * k + i]; }
    }
    return value;
}
```

| Function | What it does |
|---|---|
| [`normal_cdf`](#normal_cdf) | Tells you how likely it is that a normal value is at or below a given number. |
| [`normal_quantile`](#normal_quantile) | Tells you which value has a given share of the normal values below it. |
| [`student_t_cdf`](#student_t_cdf) | Tells you how likely it is that a Student t value is at or below a given number. |
| [`student_t_quantile`](#student_t_quantile) | Tells you which Student t value has a given share of the values below it. |
| [`coverage_factor`](#coverage_factor) | Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. |
| [`expanded_uncertainty`](#expanded_uncertainty) | Tells you the wide range around your result that holds the true value with the chance you want. |
| [`coverage_probability`](#coverage_probability) | Tells you how likely it is that the true value is inside a range of a given width. |
| [`type_b_degrees_of_freedom`](#type_b_degrees_of_freedom) | Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. |
| [`combined_standard_uncertainty`](#combined_standard_uncertainty) | Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. |
| [`combined_standard_uncertainty_correlated`](#combined_standard_uncertainty_correlated) | Tells you how uncertain a result is when some inputs are linked to each other. |
| [`combined_standard_uncertainty_covariance`](#combined_standard_uncertainty_covariance) | Tells you how uncertain a result is when you know the covariance table of the inputs. |
| [`effective_degrees_of_freedom`](#effective_degrees_of_freedom) | Tells you how much data supports the final uncertainty. |
| [`uniform_open`](#uniform_open) | Turns random bits into a random number between 0 and 1. |
| [`mc_summary`](#mc_summary) | Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. |
| [`sample`](#sample) | Draws one random value from a distribution that you describe. |
| [`monte_carlo_fixed`](#monte_carlo_fixed) | Finds the uncertainty of a result by trying a fixed number of random inputs. |
| [`monte_carlo_adaptive`](#monte_carlo_adaptive) | Finds the uncertainty by trying batches of random inputs until the answer is stable. |
| [`uncertainty_budget`](#uncertainty_budget) | Does the whole job in one call. |
| [`sensitivity_coefficients`](#sensitivity_coefficients) | Tells you how much the result changes when you change one input a little. |
| [`mixed_derivatives`](#mixed_derivatives) | Tells you how the result changes when you change two inputs together. |
| [`second_order_standard_uncertainty`](#second_order_standard_uncertainty) | Tells you how uncertain a result is when the model bends a lot. |
| [`uncertainty_contributions`](#uncertainty_contributions) | Tells you how much each input adds to the combined standard uncertainty. |
| [`contribution_shares`](#contribution_shares) | Tells you which share of the total variance each input causes. |
| [`relative_uncertainty_power_model`](#relative_uncertainty_power_model) | Finds the relative uncertainty of a result that is a product of powers of the inputs. |
| [`output_covariance`](#output_covariance) | Finds how several results vary together when they come from the same inputs. |
| [`output_correlation`](#output_correlation) | Turns the covariance matrix of several results into a correlation matrix. |
| [`coverage_factor_trapezoidal`](#coverage_factor_trapezoidal) | Finds the coverage factor for a result that has a trapezoidal spread, for a given probability. |
| [`coverage_probability_trapezoidal`](#coverage_probability_trapezoidal) | Finds the coverage probability for a result that has a trapezoidal spread, for a given coverage factor. |
| [`coverage_factor_arcsine`](#coverage_factor_arcsine) | Finds the coverage factor for a result that has an arcsine spread, for a given probability. |
| [`coverage_region_probability`](#coverage_region_probability) | Finds how likely it is that the true values of several results are all inside a region of a given size. |
| [`coverage_region_factor`](#coverage_region_factor) | Finds the size of the region that holds the true values of several results with a given probability. |
| [`monte_carlo_fixed_correlated`](#monte_carlo_fixed_correlated) | Finds the uncertainty of a result by trying random inputs that are linked to each other. |
| [`type_a_evaluation`](#type_a_evaluation) | Finds the mean, the spread and the standard uncertainty of a list of repeated readings. |
| [`type_a_covariance_of_means`](#type_a_covariance_of_means) | Tells you how the means of two lists of paired readings vary together. |
| [`type_a_correlation`](#type_a_correlation) | Tells you how strongly the means of two lists of paired readings are linked, from -1 to 1. |
| [`gum_validation`](#gum_validation) | Checks whether the GUM result and the Monte Carlo result agree. |
| [`mc_multivariate_summary`](#mc_multivariate_summary) | Turns Monte Carlo trials of several results into means and a covariance matrix. |
| [`mc_coverage_region_factor`](#mc_coverage_region_factor) | Finds the coverage factor of a region for several results from Monte Carlo trials. |
| [`type_b_rectangular`](#type_b_rectangular) | Gives the standard uncertainty when you only know that the value lies between two limits and every place between them is equally likely. |
| [`type_b_triangular`](#type_b_triangular) | Gives the standard uncertainty when you know the limits and the value is most likely near the middle. |
| [`type_b_arcsine`](#type_b_arcsine) | Gives the standard uncertainty when you know the limits and the value is most likely near the two ends, as for a swinging signal. |
| [`type_b_trapezoidal`](#type_b_trapezoidal) | Gives the standard uncertainty for a flat-topped shape with sloping sides. |
| [`type_b_curvilinear_trapezoidal`](#type_b_curvilinear_trapezoidal) | Gives the standard uncertainty for limits that are themselves uncertain by a known amount. |

### `normal_cdf`

**In plain words:** Tells you how likely it is that a normal value is at or below a given number. The number is counted in standard deviations from the mean.
- **Call:**

```c
int32_t rm_gum_normal_cdf(double z, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `double` | with no unit | the value, in standard deviations | It can be any number, and it can be infinity. It cannot be NaN. |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The cumulative probability, from 0 to 1.
- **Errors:** Returns 1 (`invalid_input`) when `z` is NaN. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_normal_cdf_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
double out;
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
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` | with no unit | the cumulative probability | It must be finite and strictly between 0 and 1. |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The value, in standard deviations, with no unit.
- **Errors:** Returns 1 (`invalid_input`) when `p` is not finite, or is 0 or 1 or outside that range. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_normal_quantile_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
double out;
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
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `double` | with no unit | the value | It must not be NaN. |
| `nu` | `double` | with no unit | the degrees of freedom | It must be finite and greater than 0. It can be a fraction. |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The cumulative probability, from 0 to 1.
- **Errors:** Returns 1 (`invalid_input`) when `t` is NaN, `nu` is not finite, `nu` is zero or negative, or the calculation does not converge. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_student_t_cdf_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
double out;
int32_t status = rm_gum_student_t_cdf(2.0, 10.0, &out, NULL);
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
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` | with no unit | the cumulative probability | It must be finite and strictly between 0 and 1. |
| `nu` | `double` | with no unit | the degrees of freedom | It must be finite and greater than 0. |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The t value, with no unit.
- **Errors:** Returns 1 (`invalid_input`) when `p` is outside 0 to 1, `nu` is not finite or is not positive, or the calculation does not converge. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_student_t_quantile_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
double out;
int32_t status = rm_gum_student_t_quantile(0.975, 10.0, &out, NULL);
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
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` | with no unit | the coverage probability | It must be finite and strictly between 0 and 1. |
| `nu` | `double` | with no unit | the degrees of freedom | It must be greater than 0. Infinity selects the normal distribution. |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The coverage factor k, with no unit.
- **Errors:** Returns 1 (`invalid_input`) when `p` is outside 0 to 1 or is not finite, `nu` is NaN or is not positive, or the calculation does not converge. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_coverage_factor_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
double out;
int32_t status = rm_gum_coverage_factor(0.95, 10.0, &out, NULL);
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
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u_c` | `double` | in the unit of the result | the combined standard uncertainty | It must be finite and not negative. |
| `p` | `double` | with no unit | the coverage probability | It must be finite and strictly between 0 and 1. |
| `nu` | `double` | with no unit | the degrees of freedom | It must be greater than 0. Infinity is allowed. |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The expanded uncertainty, in the unit of the result.
- **Errors:** Returns 1 (`invalid_input`) when `u_c` is negative or not finite, `p` is outside 0 to 1, or `nu` is NaN or not positive. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_expanded_uncertainty_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
double out;
int32_t status = rm_gum_expanded_uncertainty(0.5, 0.95, 10.0, &out, NULL);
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
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` | with no unit | the coverage factor | It must not be negative. Infinity is allowed. |
| `nu` | `double` | with no unit | the degrees of freedom | It must be greater than 0. Infinity is allowed. |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The coverage probability, from 0 to 1. A `k` of infinity gives 1.
- **Errors:** Returns 1 (`invalid_input`) when `k` is negative or NaN, or `nu` is NaN or not positive. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_coverage_probability_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
double out;
int32_t status = rm_gum_coverage_probability(2.0, 10.0, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.92661196522926
```

- **Method:** It takes the probability that a Student t value, or a normal value, lies between minus `k` and `k`.

### `type_b_degrees_of_freedom`

**In plain words:** Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. You say how sure you are of that uncertainty.
- **Call:**

```c
int32_t rm_gum_type_b_degrees_of_freedom(double relative_uncertainty, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `relative_uncertainty` | `double` | - | how uncertain the uncertainty itself is, as a fraction with no unit | It must be finite and not negative. A value of 0.25 means 25 percent. |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The degrees of freedom, with no unit. A value of 0 gives infinity.
- **Errors:** Returns 1 (`invalid_input`) when the input is not finite or is negative, or the result is too large to store. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_type_b_degrees_of_freedom_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
double out;
int32_t status = rm_gum_type_b_degrees_of_freedom(0.25, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 8
```

- **Method:** It divides 1 by two times the square of the relative uncertainty.

### `combined_standard_uncertainty`

**In plain words:** Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. Use it when the inputs are not linked to each other.
- **Call:**

```c
int32_t rm_gum_combined_standard_uncertainty(const double *c, size_t c_len, const double *u, size_t u_len, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `const double *, with length in `c_len` (`size_t`)` | in the unit of the result per unit of each input | the sensitivity coefficients | Each must be finite. The list must have at least one value. |
| `u` | `const double *, with length in `u_len` (`size_t`)` | in the unit of each input | the standard uncertainties of the inputs | Each must be finite and not negative. The list must be as long as `c`. |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The combined standard uncertainty, in the unit of the result.
- **Errors:** Returns 1 (`invalid_input`) when an input is not finite (NaN or infinity), a standard uncertainty is negative, a list is empty, or the lists have different lengths. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_combined_standard_uncertainty_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
const double c[] = {1, 2, -1};
const double u[] = {0.1, 0.2, 0.3};
double out;
int32_t status = rm_gum_combined_standard_uncertainty(c, 3, u, 3, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.509901951359279
```

- **Method:** It adds the squares of each coefficient times its uncertainty and takes the square root.

### `combined_standard_uncertainty_correlated`

**In plain words:** Tells you how uncertain a result is when some inputs are linked to each other. You give the strength of each link as a correlation number.
- **Call:**

```c
int32_t rm_gum_combined_standard_uncertainty_correlated(const double *c, size_t c_len, const double *u, size_t u_len, const double *r, size_t r_len, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `const double *, with length in `c_len` (`size_t`)` | in the unit of the result per unit of each input | the sensitivity coefficients | Each must be finite. |
| `u` | `const double *, with length in `u_len` (`size_t`)` | in the unit of each input | the standard uncertainties | Each must be finite and not negative. |
| `r` | `const double *, with length in `r_len` (`size_t`)` | - | the correlation matrix, with no unit, as a flat list row by row | It must hold n times n values. Each value is from -1 to 1, the matrix is symmetric, and the diagonal is 1. |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The combined standard uncertainty, in the unit of the result.
- **Errors:** Returns 1 (`invalid_input`) when an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is not 1, a value is outside -1 to 1, or the matrix gives a negative variance. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_combined_standard_uncertainty_correlated_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
const double c[] = {1, 1};
const double u[] = {0.1, 0.2};
const double r[] = {1, 0.5, 0.5, 1};
double out;
int32_t status = rm_gum_combined_standard_uncertainty_correlated(c, 2, u, 2, r, 4, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.264575131106459
```

- **Method:** It adds the products of two coefficients, two uncertainties and their correlation for every pair of inputs, then takes the square root.

### `combined_standard_uncertainty_covariance`

**In plain words:** Tells you how uncertain a result is when you know the covariance table of the inputs. Use it when you have covariances and not correlations.
- **Call:**

```c
int32_t rm_gum_combined_standard_uncertainty_covariance(const double *c, size_t c_len, const double *v, size_t v_len, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `const double *, with length in `c_len` (`size_t`)` | in the unit of the result per unit of each input | the sensitivity coefficients | Each must be finite. |
| `v` | `const double *, with length in `v_len` (`size_t`)` | in the product of the units of the two inputs | the covariance matrix as a flat list row by row | It must hold n times n values. It is symmetric, and the diagonal values are not negative. |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The combined standard uncertainty, in the unit of the result.
- **Errors:** Returns 1 (`invalid_input`) when an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is negative, or the matrix gives a negative variance. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_combined_standard_uncertainty_covariance_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
const double c[] = {1, 1};
const double v[] = {0.01, 0.005, 0.005, 0.04};
double out;
int32_t status = rm_gum_combined_standard_uncertainty_covariance(c, 2, v, 4, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.244948974278318
```

- **Method:** It adds the products of two coefficients and their covariance for every pair of inputs, then takes the square root.

### `effective_degrees_of_freedom`

**In plain words:** Tells you how much data supports the final uncertainty. You need it to choose the right coverage factor when some inputs come from few measurements.
- **Call:**

```c
int32_t rm_gum_effective_degrees_of_freedom(const double *c, size_t c_len, const double *u, size_t u_len, const double *nu, size_t nu_len, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `const double *, with length in `c_len` (`size_t`)` | in the unit of the result per unit of each input | the sensitivity coefficients | Each must be finite. |
| `u` | `const double *, with length in `u_len` (`size_t`)` | in the unit of each input | the standard uncertainties | Each must be finite and not negative. |
| `nu` | `const double *, with length in `nu_len` (`size_t`)` | with no unit | the degrees of freedom of each input | Each must be greater than 0. Infinity is allowed. |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The effective degrees of freedom, with no unit. It can be infinity.
- **Errors:** Returns 1 (`invalid_input`) when an input is not finite (except infinity in `nu`), a standard uncertainty is negative, a degrees-of-freedom value is zero or negative, a list is empty or has the wrong length, or all contributions are zero. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_effective_degrees_of_freedom_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
const double c[] = {1, 2, -1};
const double u[] = {0.1, 0.2, 0.3};
const double nu[] = {9, 4, 50};
double out;
int32_t status = rm_gum_effective_degrees_of_freedom(c, 3, u, 3, nu, 3, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 10.284323337503
```

- **Method:** It uses the Welch-Satterthwaite formula, which divides the fourth power of the combined uncertainty by the sum of each contribution to the fourth power over its degrees of freedom.

### `uniform_open`

**In plain words:** Turns random bits into a random number between 0 and 1. The number is never exactly 0 and never exactly 1.
- **Call:**

```c
int32_t rm_gum_uniform_open(uint64_t bits, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `bits` | `uint64_t` | none | random bits; the top bits make the value | any 64-bit whole number |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). A number strictly between 0 and 1, with no unit.
- **Errors:** Never returns 1 (`invalid_input`). Returns 4 (`null_pointer`) when `out` is null.
- **Single precision:** `rm_gum_uniform_open_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
double out;
int32_t status = rm_gum_uniform_open(UINT64_C(1), &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 1.11022302462516e-16
```

- **Method:** It uses the top bits of the integer and adds one half, so that the value is exact.

### `mc_summary`

**In plain words:** Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. Use it when you ran the trials yourself.
- **Call:**

```c
int32_t rm_gum_mc_summary(double *values, size_t values_len, double p, rm_gum_mc_summary_values *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `double *, with length in `values_len` (`size_t`)` | in the unit of the result | the model values of all trials | Each must be finite. The function sorts the list in place. You need enough values for the chosen `p`. |
| `p` | `double` | with no unit | the coverage probability | It must be finite and strictly between 0 and 1. |
| `out` | `rm_gum_mc_summary_values *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `rm_gum_mc_summary_values`. Fields: `mean` (`double`), `standard_uncertainty` (`double`), `symmetric_low` (`double`), `symmetric_high` (`double`), `shortest_low` (`double`), `shortest_high` (`double`). The ends are in the unit of the result.
- **Errors:** Returns 1 (`invalid_input`) when a value is not finite, `p` is outside 0 to 1, or the list is too short for `p`. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_mc_summary_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
double values[101];
for (int i = 0; i < 101; i++) { values[i] = i / 10.0; }
rm_gum_mc_summary_values out;
int32_t status = rm_gum_mc_summary(values, 101, 0.95, &out, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", status, out.mean, out.standard_uncertainty, out.symmetric_low, out.symmetric_high);
```

```text
0 5 2.93001706479672 0.2 9.8
```

- **Method:** It sorts the values, finds the mean and standard deviation, and reads the range ends from the sorted list.

### `sample`

**In plain words:** Draws one random value from a distribution that you describe. Use it to try one possible value of an input.
- **Call:**

```c
int32_t rm_gum_sample(const rm_gum_distribution *distribution, rm_gum_random_fn rng, void *rng_ctx, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distribution` | `const rm_gum_distribution *` | unit of the quantity | the distribution to draw from | not null |
| `rng` | `rm_gum_random_fn` | none | your random source: returns a 64-bit random word | not null |
| `rng_ctx` | `void *` | none | pointer that is passed to the random source; holds its state | may be null |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). One random value, in the unit of the quantity.
- **Errors:** Returns 1 (`invalid_input`) when a number is not finite, a standard deviation or scale is negative, `upper` is not greater than `lower`, the mode is outside the bounds, the degrees of freedom are not positive, or a gamma draw does not converge. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_sample_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
rm_gum_distribution d = {10, 0.2, 0, RM_GUM_DIST_NORMAL};
uint64_t seed = 1;
double out;
int32_t status = rm_gum_sample(&d, splitmix, &seed, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 9.99435005078083
```

- **Method:** It uses the Box-Muller method for the normal distribution and the Marsaglia-Tsang method for the gamma draw of the Student t distribution.

### `monte_carlo_fixed`

**In plain words:** Finds the uncertainty of a result by trying a fixed number of random inputs. Use it when the simple method does not fit your model.
- **Call:**

```c
int32_t rm_gum_monte_carlo_fixed(rm_gum_model_fn model, void *model_ctx, const rm_gum_distribution *inputs, size_t inputs_len, rm_gum_random_fn rng, void *rng_ctx, double p, double *x, size_t x_len, double *values, size_t values_len, rm_gum_mc_summary_values *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `rm_gum_model_fn` | none | your model: a function that gets the inputs and returns the value | not null |
| `model_ctx` | `void *` | none | pointer that is passed to the model | may be null |
| `inputs` | `const rm_gum_distribution *, with length in `inputs_len` (`size_t`)` | unit of each input | one distribution for each input | 1 to 64 values |
| `rng` | `rm_gum_random_fn` | none | your random source: returns a 64-bit random word | not null |
| `rng_ctx` | `void *` | none | pointer that is passed to the random source; holds its state | may be null |
| `p` | `double` | with no unit | the coverage probability | It must be finite and strictly between 0 and 1. |
| `x` | `double *, with length in `x_len` (`size_t`)` | - | a work list as long as `inputs` | - |
| `values` | `double *, with length in `values_len` (`size_t`)` | - | a list for the model values | Its length is the number of trials. |
| `out` | `rm_gum_mc_summary_values *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `rm_gum_mc_summary_values`. Fields: `mean` (`double`), `standard_uncertainty` (`double`), `symmetric_low` (`double`), `symmetric_high` (`double`), `shortest_low` (`double`), `shortest_high` (`double`). The ends are in the unit of the result.
- **Errors:** Returns 1 (`invalid_input`) when `inputs` is empty, a list has the wrong length, `p` is outside 0 to 1, a distribution is not valid, the model gives a value that is not finite, or `values` is too short for `p`. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_monte_carlo_fixed_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
const rm_gum_distribution inputs[] = {{10, 0.2, 0, RM_GUM_DIST_NORMAL}, {1, 3, 0, RM_GUM_DIST_RECTANGULAR}};
static double values[20000];
double x[2];
uint64_t seed = 1;
rm_gum_mc_summary_values out;
int32_t status = rm_gum_monte_carlo_fixed(product, NULL, inputs, 2, splitmix, &seed, 0.95, x, 2, values, 20000, &out, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", status, out.mean, out.standard_uncertainty, out.symmetric_low, out.symmetric_high);
```

```text
0 19.9579258558221 5.8078261391498 10.4555324919106 29.6068260313873
```

- **Method:** It draws each input, runs the model, and summarises all values with `mc_summary`.

### `monte_carlo_adaptive`

**In plain words:** Finds the uncertainty by trying batches of random inputs until the answer is stable. Use it when you do not know how many trials you need.
- **Call:**

```c
int32_t rm_gum_monte_carlo_adaptive(rm_gum_model_fn model, void *model_ctx, const rm_gum_distribution *inputs, size_t inputs_len, rm_gum_random_fn rng, void *rng_ctx, double p, uint32_t significant_digits, double *x, size_t x_len, double *values, size_t values_len, rm_gum_mc_result *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `rm_gum_model_fn` | none | your model: a function that gets the inputs and returns the value | not null |
| `model_ctx` | `void *` | none | pointer that is passed to the model | may be null |
| `inputs` | `const rm_gum_distribution *, with length in `inputs_len` (`size_t`)` | unit of each input | one distribution for each input | 1 to 64 values |
| `rng` | `rm_gum_random_fn` | none | your random source: returns a 64-bit random word | not null |
| `rng_ctx` | `void *` | none | pointer that is passed to the random source; holds its state | may be null |
| `p` | `double` | with no unit | the coverage probability | It must be finite and strictly between 0 and 1. |
| `significant_digits` | `uint32_t` | none | how many digits must be stable | 1 to 15 (1 to 6 for `gum_validation`) |
| `x` | `double *, with length in `x_len` (`size_t`)` | - | a work list as long as `inputs` | - |
| `values` | `double *, with length in `values_len` (`size_t`)` | - | a list for the model values | Its length is the most trials the run can make. |
| `out` | `rm_gum_mc_result *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `rm_gum_mc_result`. Fields: `summary` (`rm_gum_mc_summary_values` as above), `trials` (`uint64_t`), `batches` (`uint64_t`), `numerical_tolerance` (`double`).
- **Errors:** Returns 1 (`invalid_input`) when `inputs` is empty, a list has the wrong length, `p` is outside 0 to 1, `significant_digits` is outside 1 to 15, a distribution is not valid, the model gives a value that is not finite, or `values` is too short to reach the stable answer. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_monte_carlo_adaptive_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
const rm_gum_distribution inputs[] = {{10, 0.2, 0, RM_GUM_DIST_NORMAL}, {1, 3, 0, RM_GUM_DIST_RECTANGULAR}};
static double values[200000];
double x[2];
uint64_t seed = 1;
rm_gum_mc_result out;
int32_t status = rm_gum_monte_carlo_adaptive(product, NULL, inputs, 2, splitmix, &seed, 0.95, 2, x, 2, values, 200000, &out, NULL);
printf("%d %.15g %.15g %llu %llu\n", status, out.summary.mean, out.summary.standard_uncertainty, (unsigned long long)out.trials, (unsigned long long)out.batches);
```

```text
0 20.0285348687061 5.79074498427755 100000 10
```

- **Method:** It adds batches of 10,000 trials and stops when the results agree to the digits you asked for.

### `uncertainty_budget`

**In plain words:** Does the whole job in one call. It finds the result, its uncertainty and the range to report. Use it when you want one answer and not each step.
- **Call:**

```c
int32_t rm_gum_uncertainty_budget(rm_gum_taylor_fn model, void *model_ctx, const double *x, size_t x_len, const double *u, size_t u_len, const double *nu, size_t nu_len, const double *r, size_t r_len, double p, double *c, size_t c_len, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `rm_gum_taylor_fn` | none | your model: a function that gets the inputs and returns the value | not null |
| `model_ctx` | `void *` | none | pointer that is passed to the model | may be null |
| `x` | `const double *, with length in `x_len` (`size_t`)` | - | the input values, in their own units | Each must be finite. The list must have at least one value. |
| `u` | `const double *, with length in `u_len` (`size_t`)` | in the unit of each input | the standard uncertainties | Each must be finite and not negative. |
| `nu` | `const double *, with length in `nu_len` (`size_t`)` | with no unit | the degrees of freedom of each input | Each must be greater than 0. Infinity is allowed. |
| `r` | `const double *, with length in `r_len` (`size_t`)` | - | the correlation matrix, or none | If you give it, every `nu` must be infinity. |
| `p` | `double` | with no unit | the coverage probability | It must be finite and strictly between 0 and 1. |
| `c` | `double *, with length in `c_len` (`size_t`)` | result unit per input unit | your list for the sensitivity coefficients | same length as `x` |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` points to 5 `double` values: `y` (model value at `x`), `combined_standard_uncertainty` (combined standard uncertainty), `effective_degrees_of_freedom` (effective degrees of freedom (no unit)), `coverage_factor` (coverage factor (no unit)), `expanded_uncertainty` (expanded uncertainty).
- **Errors:** Returns 1 (`invalid_input`) when any step below it fails, or when you give a correlation matrix and a finite degrees-of-freedom value. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_uncertainty_budget_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
const double x[] = {10, 2};
const double u[] = {0.2, 0.1};
const double nu[] = {50, 20};
double c[2];
double out[5];
int32_t status = rm_gum_uncertainty_budget(dual_product, NULL, x, 2, u, 2, nu, 2, NULL, 0, 0.95, c, 2, out, NULL);
printf("%d %.15g %.15g %.15g %.15g %.15g %.15g %.15g\n", status, out[0], out[1], out[2], out[3], out[4], c[0], c[1]);
```

```text
2308 10 0.2 0 0 1 9.61586661245692 2.11741363203251
```

- **Method:** It runs the sensitivity, combination, degrees-of-freedom and coverage steps in this order.

### `sensitivity_coefficients`

**In plain words:** Tells you how much the result changes when you change one input a little. It does this for every input, and it also gives you the result itself. You write the model one time and the library does the rest.
- **Call:**

```c
int32_t rm_gum_sensitivity_coefficients(rm_gum_taylor_fn model, void *model_ctx, const double *x, size_t x_len, double *c, size_t c_len, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `rm_gum_taylor_fn` | none | your model: a function that gets the inputs and returns the value | not null |
| `model_ctx` | `void *` | none | pointer that is passed to the model | may be null |
| `x` | `const double *, with length in `x_len` (`size_t`)` | - | the input values, in their own units | Each must be finite. The list must have at least one value. |
| `c` | `double *, with length in `c_len` (`size_t`)` | result unit per input unit | your list for the sensitivity coefficients | same length as `x` |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` is the model value (`double`). Your list `c` gets the sensitivity coefficients.
- **Errors:** Returns 1 (`invalid_input`) when an input is not finite, `x` is empty, a buffer has the wrong length, or the model gives a value that is not finite. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_sensitivity_coefficients_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
const double x[] = {10, 2};
double c[2];
double out;
int32_t status = rm_gum_sensitivity_coefficients(dual_product, NULL, x, 2, c, 2, &out, NULL);
printf("%d %.15g %.15g %.15g\n", status, out, c[0], c[1]);
```

```text
0 20 2 10
```

- **Method:** It runs the model once for each input with dual numbers, which gives exact derivatives and needs no step size.

### `mixed_derivatives`

**In plain words:** Tells you how the result changes when you change two inputs together. You need it when the first-order sensitivities are not enough.
- **Call:**

```c
int32_t rm_gum_mixed_derivatives(rm_gum_taylor_fn model, void *model_ctx, const double *x, size_t x_len, size_t i, size_t j, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `rm_gum_taylor_fn` | none | your model: a function that gets the inputs and returns the value | not null |
| `model_ctx` | `void *` | none | pointer that is passed to the model | may be null |
| `x` | `const double *, with length in `x_len` (`size_t`)` | - | the input values, in their own units | Each must be finite. The list must have at least one value. |
| `i` | `size_t` | none | index of the first input, counted from 0 | below the number of inputs |
| `j` | `size_t` | none | index of the second input, counted from 0 | below the number of inputs |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` points to 10 `double` values: `value` (model value at `x`), `d_i` (first derivative by input i), `d_j` (first derivative by input j), `d_ii` (second derivative by i and i), `d_ij` (second derivative by i and j), `d_jj` (second derivative by j and j), `d_iii` (third derivative by i, i, i), `d_iij` (third derivative by i, i, j), `d_ijj` (third derivative by i, j, j), `d_jjj` (third derivative by j, j, j).
- **Errors:** Returns 1 (`invalid_input`) when an input is not finite, `x` is empty, `i` or `j` is not less than the length of `x`, the work list has the wrong length, or the model gives a value that is not finite. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_mixed_derivatives_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
const double x[] = {10, 2};
double out[10];
int32_t status = rm_gum_mixed_derivatives(jet_sum, NULL, x, 2, 0, 1, out, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", status, out[0], out[1], out[2], out[4]);
```

```text
0 12 1 1 0
```

- **Method:** It runs the model with jets, which carry the derivatives through each step of the calculation.

### `second_order_standard_uncertainty`

**In plain words:** Tells you how uncertain a result is when the model bends a lot. The simple method can be too small then. Use this one when the inputs are independent and follow the normal distribution.
- **Call:**

```c
int32_t rm_gum_second_order_standard_uncertainty(rm_gum_taylor_fn model, void *model_ctx, const double *x, size_t x_len, const double *u, size_t u_len, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `rm_gum_taylor_fn` | none | your model: a function that gets the inputs and returns the value | not null |
| `model_ctx` | `void *` | none | pointer that is passed to the model | may be null |
| `x` | `const double *, with length in `x_len` (`size_t`)` | - | the input values, in their own units | Each must be finite. The list must have at least one value. |
| `u` | `const double *, with length in `u_len` (`size_t`)` | in the unit of each input | the standard uncertainties | Each must be finite and not negative. The list must be as long as `x`. |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The combined standard uncertainty with second-order terms, in the unit of the result.
- **Errors:** Returns 1 (`invalid_input`) when an input is not finite, a list is empty or has the wrong length, a standard uncertainty is negative, or the result is not a real number. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_second_order_standard_uncertainty_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
const double x[] = {3, 4};
const double u[] = {0.1, 0.1};
double out;
int32_t status = rm_gum_second_order_standard_uncertainty(jet_sum, NULL, x, 2, u, 2, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.14142135623731
```

- **Method:** It adds the second derivatives of the model to the first-order sum, using jets.

### `uncertainty_contributions`

**In plain words:** Tells you how much each input adds to the combined standard uncertainty.
- **Call:**

```c
int32_t rm_gum_uncertainty_contributions(const double *c, size_t c_len, const double *u, size_t u_len, double *contributions, size_t contributions_len, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `const double *, with length in `c_len` (`size_t`)` | result unit per input unit | sensitivity coefficients | not empty, finite |
| `u` | `const double *, with length in `u_len` (`size_t`)` | unit of each input | standard uncertainties | finite, not negative, same length as `c` |
| `contributions` | `double *, with length in `contributions_len` (`size_t`)` | unit of the result | your list for the contributions | same length as `c` |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` is the combined standard uncertainty (`double`, unit of the result). Your list gets the contributions, in the unit of the result.
- **Errors:** Returns 1 (`invalid_input`) when a list is empty, a value is not finite, an uncertainty is negative, or the lists have different lengths. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_uncertainty_contributions_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
const double c[] = {1, 2};
const double u[] = {0.1, 0.2};
double parts[2];
double out;
int32_t status = rm_gum_uncertainty_contributions(c, 2, u, 2, parts, 2, &out, NULL);
printf("%d %.15g %.15g %.15g\n", status, out, parts[0], parts[1]);
```

```text
0 0.412310562561766 0.1 0.4
```

- **Method:** It finds |c_i| u_i for each input and the combined standard uncertainty.

### `contribution_shares`

**In plain words:** Tells you which share of the total variance each input causes.
- **Call:**

```c
int32_t rm_gum_contribution_shares(const double *c, size_t c_len, const double *u, size_t u_len, double *contributions, size_t contributions_len, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `const double *, with length in `c_len` (`size_t`)` | result unit per input unit | sensitivity coefficients | not empty, finite |
| `u` | `const double *, with length in `u_len` (`size_t`)` | unit of each input | standard uncertainties | finite, not negative, same length as `c` |
| `contributions` | `double *, with length in `contributions_len` (`size_t`)` | none | your list for the shares | same length as `c` |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` is the combined standard uncertainty (`double`, unit of the result). Your list gets the shares, with no unit.
- **Errors:** Returns 1 (`invalid_input`) when a list is empty, a value is not finite, an uncertainty is negative, or the lists have different lengths; the combined uncertainty is zero (`no_value`). Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_contribution_shares_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
const double c[] = {1, 2};
const double u[] = {0.1, 0.2};
double parts[2];
double out;
int32_t status = rm_gum_contribution_shares(c, 2, u, 2, parts, 2, &out, NULL);
printf("%d %.15g %.15g %.15g\n", status, out, parts[0], parts[1]);
```

```text
0 0.412310562561766 0.0588235294117647 0.941176470588235
```

- **Method:** It divides the square of each contribution by the sum of all squares.

### `relative_uncertainty_power_model`

**In plain words:** Finds the relative uncertainty of a result that is a product of powers of the inputs.
- **Call:**

```c
int32_t rm_gum_relative_uncertainty_power_model(const double *p, size_t p_len, const double *x, size_t x_len, const double *u, size_t u_len, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `const double *, with length in `p_len` (`size_t`)` | none | exponents of the power model | not empty, finite |
| `x` | `const double *, with length in `x_len` (`size_t`)` | unit of each input | input values | finite, not zero, same length as `p` |
| `u` | `const double *, with length in `u_len` (`size_t`)` | unit of each input | standard uncertainties | finite, not negative, same length as `p` |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The relative uncertainty, with no unit.
- **Errors:** Returns 1 (`invalid_input`) when a list is empty, a value is not finite, `x` is zero, an uncertainty is negative, or the lists have different lengths. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_relative_uncertainty_power_model_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
const double p[] = {1, 2};
const double x[] = {10, 5};
const double u[] = {0.1, 0.1};
double out;
int32_t status = rm_gum_relative_uncertainty_power_model(p, 2, x, 2, u, 2, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.0412310562561766
```

- **Method:** It takes the square root of the sum of (p_i u_i / x_i) squared.

### `output_covariance`

**In plain words:** Finds how several results vary together when they come from the same inputs.
- **Call:**

```c
int32_t rm_gum_output_covariance(const double *c, size_t c_len, size_t m, const double *v, size_t v_len, double *covariance, size_t covariance_len, uint32_t *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `const double *, with length in `c_len` (`size_t`)` | result unit per input unit | sensitivity matrix, m rows by n columns, row by row | finite, not empty |
| `m` | `size_t` | none | number of outputs | whole number, 1 or more |
| `v` | `const double *, with length in `v_len` (`size_t`)` | input unit squared | covariance matrix of the inputs, n by n, row by row | finite, symmetric, no negative value on the diagonal |
| `covariance` | `double *, with length in `covariance_len` (`size_t`)` | result unit squared | your list for the m by m result | m*m values |
| `out` | `uint32_t *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** The buffers fill the result. `out` is set to 0 (`uint32_t`); you can ignore it.
- **Errors:** Returns 1 (`invalid_input`) when `m` is zero, a list has the wrong length, a value is not finite, or `v` is not symmetric; the variance is negative or overflows (`no_value`). Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_output_covariance_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
const double c[] = {1, 0, 1, 1};
const double v[] = {0.01, 0, 0, 0.04};
double cov[4];
uint32_t out = 9;
int32_t status = rm_gum_output_covariance(c, 4, 2, v, 4, cov, 4, &out, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", status, cov[0], cov[1], cov[2], cov[3]);
```

```text
0 0.01 0.01 0.01 0.05
```

- **Method:** It finds C V C-transposed, where C is the sensitivity matrix and V the input covariance matrix.

### `output_correlation`

**In plain words:** Turns the covariance matrix of several results into a correlation matrix.
- **Call:**

```c
int32_t rm_gum_output_correlation(const double *u_y, size_t u_y_len, size_t m, double *correlation, size_t correlation_len, uint32_t *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u_y` | `const double *, with length in `u_y_len` (`size_t`)` | result unit squared | covariance matrix of the outputs, m by m, row by row | finite, symmetric, positive on the diagonal |
| `m` | `size_t` | none | number of outputs | whole number, 1 or more |
| `correlation` | `double *, with length in `correlation_len` (`size_t`)` | none | your list for the m by m result | m*m values |
| `out` | `uint32_t *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** The buffers fill the result. `out` is set to 0 (`uint32_t`); you can ignore it.
- **Errors:** Returns 1 (`invalid_input`) when `m` is zero, the list has the wrong length, a value is not finite, or the matrix is not symmetric; a diagonal value is not positive (`no_value`). Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_output_correlation_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
const double u_y[] = {0.04, 0.01, 0.01, 0.09};
double corr[4];
uint32_t out = 9;
int32_t status = rm_gum_output_correlation(u_y, 4, 2, corr, 4, &out, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", status, corr[0], corr[1], corr[2], corr[3]);
```

```text
0 1 0.166666666666667 0.166666666666667 1
```

- **Method:** It divides each covariance by the product of the two standard uncertainties.

### `coverage_factor_trapezoidal`

**In plain words:** Finds the coverage factor for a result that has a trapezoidal spread, for a given probability.
- **Call:**

```c
int32_t rm_gum_coverage_factor_trapezoidal(double p, double beta, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` | none | coverage probability | finite, strictly between 0 and 1 |
| `beta` | `double` | none | ratio of the short side to the long side of the trapezoid | finite, from 0 to 1 |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The coverage factor, with no unit.
- **Errors:** Returns 1 (`invalid_input`) when `p` is outside 0 to 1 or `beta` is outside 0 to 1. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_coverage_factor_trapezoidal_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
double out;
int32_t status = rm_gum_coverage_factor_trapezoidal(0.95, 0.5, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 1.76662616130874
```

- **Method:** It solves the trapezoidal distribution function for the half width and divides it by the standard deviation sqrt((1 + beta^2)/6).

### `coverage_probability_trapezoidal`

**In plain words:** Finds the coverage probability for a result that has a trapezoidal spread, for a given coverage factor.
- **Call:**

```c
int32_t rm_gum_coverage_probability_trapezoidal(double k, double beta, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` | none | coverage factor | not negative, not NaN; infinity gives probability 1 |
| `beta` | `double` | none | ratio of the short side to the long side of the trapezoid | finite, from 0 to 1 |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The coverage probability, with no unit.
- **Errors:** Returns 1 (`invalid_input`) when `k` is negative or NaN, or `beta` is outside 0 to 1. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_coverage_probability_trapezoidal_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
double out;
int32_t status = rm_gum_coverage_probability_trapezoidal(1.5, 0.5, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.86740852501722
```

- **Method:** It inverts the solution of the coverage factor for a trapezoid.

### `coverage_factor_arcsine`

**In plain words:** Finds the coverage factor for a result that has an arcsine spread, for a given probability.
- **Call:**

```c
int32_t rm_gum_coverage_factor_arcsine(double p, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` | none | coverage probability | finite, strictly between 0 and 1 |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The coverage factor, with no unit.
- **Errors:** Returns 1 (`invalid_input`) when `p` is outside 0 to 1. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_coverage_factor_arcsine_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
double out;
int32_t status = rm_gum_coverage_factor_arcsine(0.95, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 1.40985401393021
```

- **Method:** It uses k = sqrt(2) sin(pi p / 2).

### `coverage_region_probability`

**In plain words:** Finds how likely it is that the true values of several results are all inside a region of a given size.
- **Call:**

```c
int32_t rm_gum_coverage_region_probability(double k, uint32_t m, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` | none | coverage factor of the region | not negative, not NaN; infinity gives 1 |
| `m` | `uint32_t` | none | number of outputs | whole number from 1 to 100 |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The coverage probability, with no unit.
- **Errors:** Returns 1 (`invalid_input`) when `k` is negative or NaN, or `m` is outside 1 to 100. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_coverage_region_probability_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
double out;
int32_t status = rm_gum_coverage_region_probability(2.0, 2, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.864664716763387
```

- **Method:** It uses the chi-square distribution with m degrees of freedom: p = P(chi2 <= k squared).

### `coverage_region_factor`

**In plain words:** Finds the size of the region that holds the true values of several results with a given probability.
- **Call:**

```c
int32_t rm_gum_coverage_region_factor(double p, uint32_t m, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` | none | coverage probability | finite, strictly between 0 and 1 |
| `m` | `uint32_t` | none | number of outputs | whole number from 1 to 100 |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The coverage factor, with no unit.
- **Errors:** Returns 1 (`invalid_input`) when `p` is outside 0 to 1, or `m` is outside 1 to 100. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_coverage_region_factor_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
double out;
int32_t status = rm_gum_coverage_region_factor(0.95, 2, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 2.44774683068082
```

- **Method:** It solves the chi-square equation for k with m degrees of freedom.

### `monte_carlo_fixed_correlated`

**In plain words:** Finds the uncertainty of a result by trying random inputs that are linked to each other. Use it when the inputs are correlated.
- **Call:**

```c
int32_t rm_gum_monte_carlo_fixed_correlated(rm_gum_model_fn model, void *model_ctx, const double *mean, size_t mean_len, const double *v, size_t v_len, rm_gum_random_fn rng, void *rng_ctx, double p, double *work, size_t work_len, double *values, size_t values_len, rm_gum_mc_summary_values *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `rm_gum_model_fn` | none | your model: a function that gets the inputs and returns the value | not null |
| `model_ctx` | `void *` | none | pointer that is passed to the model | may be null |
| `mean` | `const double *, with length in `mean_len` (`size_t`)` | unit of each input | means of the inputs | not empty, finite |
| `v` | `const double *, with length in `v_len` (`size_t`)` | input unit squared | covariance matrix of the inputs, n by n, row by row | finite, symmetric, no negative value on the diagonal |
| `rng` | `rm_gum_random_fn` | none | your random source: returns a 64-bit random word | not null |
| `rng_ctx` | `void *` | none | pointer that is passed to the random source; holds its state | may be null |
| `p` | `double` | none | coverage probability | finite, strictly between 0 and 1 |
| `work` | `double *, with length in `work_len` (`size_t`)` | none | your work list | at least n*n + 2*n values |
| `values` | `double *, with length in `values_len` (`size_t`)` | unit of the result | your list for the model values | its length is the number of trials |
| `out` | `rm_gum_mc_summary_values *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `rm_gum_mc_summary_values`. Fields: `mean` (`double`), `standard_uncertainty` (`double`), `symmetric_low` (`double`), `symmetric_high` (`double`), `shortest_low` (`double`), `shortest_high` (`double`). The ends are in the unit of the result.
- **Errors:** Returns 1 (`invalid_input`) when `mean` is empty or not finite, `v` is wrong or not symmetric, `p` is outside 0 to 1, or the work list is too short; a model value is not finite (`no_value`). Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_monte_carlo_fixed_correlated_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
const double mean[] = {10, 2};
const double v[] = {0.04, 0.01, 0.01, 0.01};
static double values[20000];
double work[8];
uint64_t seed = 1;
rm_gum_mc_summary_values out;
int32_t status = rm_gum_monte_carlo_fixed_correlated(product, NULL, mean, 2, v, 4, splitmix, &seed, 0.95, work, 8, values, 20000, &out, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", status, out.mean, out.standard_uncertainty, out.symmetric_low, out.symmetric_high);
```

```text
0 20.0121980714903 1.24842231244465 17.5807174150794 22.4618762591616
```

- **Method:** It draws normal inputs with the Cholesky factor of the covariance matrix, runs the model, and summarises the values.

### `type_a_evaluation`

**In plain words:** Finds the mean, the spread and the standard uncertainty of a list of repeated readings.
- **Call:**

```c
int32_t rm_gum_type_a_evaluation(const double *values, size_t values_len, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `const double *, with length in `values_len` (`size_t`)` | unit of the quantity | repeated readings | at least 2, all finite |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` points to 4 `double` values: `mean` (mean of the values), `standard_deviation` (sample standard deviation), `standard_uncertainty` (standard uncertainty), `degrees_of_freedom` (degrees of freedom, n - 1 (no unit)).
- **Errors:** Returns 1 (`invalid_input`) when the list has fewer than 2 values or a value is not finite. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_type_a_evaluation_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
const double values[] = {10.1, 10.3, 9.9, 10.2, 10.0};
double out[4];
int32_t status = rm_gum_type_a_evaluation(values, 5, out, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", status, out[0], out[1], out[2], out[3]);
```

```text
0 10.1 0.158113883008419 0.0707106781186548 4
```

- **Method:** It finds the mean, the sample standard deviation s, the standard uncertainty s/sqrt(n) and the degrees of freedom n-1, with compensated sums.

### `type_a_covariance_of_means`

**In plain words:** Tells you how the means of two lists of paired readings vary together.
- **Call:**

```c
int32_t rm_gum_type_a_covariance_of_means(const double *x, size_t x_len, const double *y, size_t y_len, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *, with length in `x_len` (`size_t`)` | unit of x | readings of the first quantity | at least 2, all finite |
| `y` | `const double *, with length in `y_len` (`size_t`)` | unit of y | readings of the second quantity, paired with `x` | same length as `x`, all finite |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The covariance of the two means, in the unit of x times the unit of y.
- **Errors:** Returns 1 (`invalid_input`) when a list has fewer than 2 values, a value is not finite, or the lists have different lengths. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_type_a_covariance_of_means_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
const double x[] = {1, 2, 3, 4, 5};
const double y[] = {2.1, 3.9, 6.2, 7.8, 10.1};
double out;
int32_t status = rm_gum_type_a_covariance_of_means(x, 5, y, 5, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.995
```

- **Method:** It sums the products of the deviations from both means and divides by n(n-1).

### `type_a_correlation`

**In plain words:** Tells you how strongly the means of two lists of paired readings are linked, from -1 to 1.
- **Call:**

```c
int32_t rm_gum_type_a_correlation(const double *x, size_t x_len, const double *y, size_t y_len, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `const double *, with length in `x_len` (`size_t`)` | unit of x | readings of the first quantity | at least 2, all finite |
| `y` | `const double *, with length in `y_len` (`size_t`)` | unit of y | readings of the second quantity, paired with `x` | same length as `x`, all finite |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The correlation, with no unit, from -1 to 1.
- **Errors:** Returns 1 (`invalid_input`) when a list has fewer than 2 values, a value is not finite, or the lists have different lengths; a standard uncertainty is zero (`no_value`). Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_type_a_correlation_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
const double x[] = {1, 2, 3, 4, 5};
const double y[] = {2.1, 3.9, 6.2, 7.8, 10.1};
double out;
int32_t status = rm_gum_type_a_correlation(x, 5, y, 5, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.998651755568965
```

- **Method:** It divides the covariance of the means by the product of the two standard uncertainties.

### `gum_validation`

**In plain words:** Checks whether the GUM result and the Monte Carlo result agree.
- **Call:**

```c
int32_t rm_gum_gum_validation(double y, double u_expanded, double low, double high, double u_mc, uint32_t significant_digits, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | `double` | unit of the result | result of the GUM method | finite |
| `u_expanded` | `double` | unit of the result | expanded uncertainty of the GUM method | finite, not negative |
| `low` | `double` | unit of the result | low end of the Monte Carlo range | finite |
| `high` | `double` | unit of the result | high end of the Monte Carlo range | finite, not less than `low` |
| `u_mc` | `double` | unit of the result | standard uncertainty of the Monte Carlo method | finite, greater than 0 |
| `significant_digits` | `uint32_t` | none | how many digits must be stable | 1 to 15 (1 to 6 for `gum_validation`) |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` points to 4 `double` values: `d_low` (difference at the low end), `d_high` (difference at the high end), `delta` (tolerance of the comparison), `passed` (true when both differences are not more than `delta` (C: 1 or 0)).
- **Errors:** Returns 1 (`invalid_input`) when an input is not finite, `u_expanded` is negative, `high` is less than `low`, `u_mc` is not positive, or `significant_digits` is outside 1 to 6. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_gum_validation_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
double out[4];
int32_t status = rm_gum_gum_validation(10.0, 0.4, 9.58, 10.42, 0.1, 2, out, NULL);
printf("%d %.15g %.15g %.15g %.15g\n", status, out[0], out[1], out[2], out[3]);
```

```text
0 0.0199999999999996 0.0199999999999996 0.005 0
```

- **Method:** It compares both ends of the GUM range with the Monte Carlo range, with a tolerance of half a unit in the last significant digit of `u_mc`.

### `mc_multivariate_summary`

**In plain words:** Turns Monte Carlo trials of several results into means and a covariance matrix.
- **Call:**

```c
int32_t rm_gum_mc_multivariate_summary(const double *values, size_t values_len, size_t m, double *estimate, size_t estimate_len, double *covariance, size_t covariance_len, uint32_t *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `const double *, with length in `values_len` (`size_t`)` | unit of the outputs | model values, `m` outputs for each trial, row by row | finite; at least 2 trials |
| `m` | `size_t` | none | number of outputs | whole number, 1 or more |
| `estimate` | `double *, with length in `estimate_len` (`size_t`)` | unit of the outputs | your list for the `m` means | m values |
| `covariance` | `double *, with length in `covariance_len` (`size_t`)` | unit squared | your list for the m by m covariance | m*m values |
| `out` | `uint32_t *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** The buffers fill the result. `out` is set to 0 (`uint32_t`); you can ignore it.
- **Errors:** Returns 1 (`invalid_input`) when a value is not finite, `m` does not divide the list, there are fewer than 2 trials, or a list has the wrong length; the covariance has no usable pivot (`no_value`). Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_mc_multivariate_summary_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
const double values[] = {1, 2, 1.1, 2.3, 0.9, 1.8, 1.2, 2.1, 1, 2.2, 0.8, 2};
double estimate[2];
double covariance[4];
uint32_t out = 9;
int32_t status = rm_gum_mc_multivariate_summary(values, 12, 2, estimate, 2, covariance, 4, &out, NULL);
printf("%d %.15g %.15g %.15g %.15g %.15g %.15g\n", status, estimate[0], estimate[1], covariance[0], covariance[1], covariance[2], covariance[3]);
```

```text
0 1 2.06666666666667 0.02 0.014 0.014 0.0306666666666667
```

- **Method:** It finds the mean of each output and the sample covariance of all outputs.

### `mc_coverage_region_factor`

**In plain words:** Finds the coverage factor of a region for several results from Monte Carlo trials.
- **Call:**

```c
int32_t rm_gum_mc_coverage_region_factor(const double *values, size_t values_len, size_t m, const double *estimate, size_t estimate_len, const double *covariance, size_t covariance_len, double p, double *work, size_t work_len, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `const double *, with length in `values_len` (`size_t`)` | unit of the outputs | model values, `m` outputs for each trial, row by row | finite; at least 2 trials |
| `m` | `size_t` | none | number of outputs | whole number, 1 or more |
| `estimate` | `const double *, with length in `estimate_len` (`size_t`)` | unit of the outputs | means of the outputs | m values, finite |
| `covariance` | `const double *, with length in `covariance_len` (`size_t`)` | unit squared | covariance matrix of the outputs | m*m values, finite |
| `p` | `double` | none | coverage probability | finite, strictly between 0 and 1 |
| `work` | `double *, with length in `work_len` (`size_t`)` | none | your work list | m*m plus the number of trials |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The coverage factor, with no unit.
- **Errors:** Returns 1 (`invalid_input`) when a value is not finite, a list has the wrong length, or `p` is outside 0 to 1; the covariance has no usable pivot (`no_value`). Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_mc_coverage_region_factor_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
const double values[] = {1, 2, 1.1, 2.3, 0.9, 1.8, 1.2, 2.1, 1, 2.2, 0.8, 2};
const double estimate[] = {1, 2.0833333333333335};
const double covariance[] = {0.02, 0.01, 0.01, 0.0376666666666667};
double work[14];
double out;
int32_t status = rm_gum_mc_coverage_region_factor(values, 12, 2, estimate, 2, covariance, 4, 0.5, work, 14, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
2305 0.998651504516602
```

- **Method:** It ranks the trials by their distance to the mean (with the Cholesky factor of the covariance) and reads the distance at rank pM.

### `type_b_rectangular`

**In plain words:** Gives the standard uncertainty when you only know that the value lies between two limits and every place between them is equally likely.
- **Call:**

```c
int32_t rm_gum_type_b_rectangular(double half_width, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | `double` | unit of the quantity | half width `a` of the interval that holds the value | finite, not negative |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The standard uncertainty, in the unit of the quantity.
- **Errors:** Returns 1 (`invalid_input`) when `half_width` is not finite or is negative. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_type_b_rectangular_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
double out;
int32_t status = rm_gum_type_b_rectangular(1.0, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.577350269189626
```

- **Method:** It divides the half width by the square root of 3.

### `type_b_triangular`

**In plain words:** Gives the standard uncertainty when you know the limits and the value is most likely near the middle.
- **Call:**

```c
int32_t rm_gum_type_b_triangular(double half_width, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | `double` | unit of the quantity | half width `a` of the interval that holds the value | finite, not negative |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The standard uncertainty, in the unit of the quantity.
- **Errors:** Returns 1 (`invalid_input`) when `half_width` is not finite or is negative. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_type_b_triangular_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
double out;
int32_t status = rm_gum_type_b_triangular(1.0, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.408248290463863
```

- **Method:** It divides the half width by the square root of 6.

### `type_b_arcsine`

**In plain words:** Gives the standard uncertainty when you know the limits and the value is most likely near the two ends, as for a swinging signal.
- **Call:**

```c
int32_t rm_gum_type_b_arcsine(double half_width, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | `double` | unit of the quantity | half width `a` of the interval that holds the value | finite, not negative |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The standard uncertainty, in the unit of the quantity.
- **Errors:** Returns 1 (`invalid_input`) when `half_width` is not finite or is negative. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_type_b_arcsine_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
double out;
int32_t status = rm_gum_type_b_arcsine(1.0, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.707106781186547
```

- **Method:** It divides the half width by the square root of 2.

### `type_b_trapezoidal`

**In plain words:** Gives the standard uncertainty for a flat-topped shape with sloping sides. Use it when the limits are not sharp.
- **Call:**

```c
int32_t rm_gum_type_b_trapezoidal(double half_width, double beta, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | `double` | unit of the quantity | half width `a` of the interval that holds the value | finite, not negative |
| `beta` | `double` | none | ratio of the short side to the long side of the trapezoid | finite, from 0 to 1 |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The standard uncertainty, in the unit of the quantity.
- **Errors:** Returns 1 (`invalid_input`) when `half_width` is not finite or is negative, or `beta` is outside 0 to 1. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_type_b_trapezoidal_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
double out;
int32_t status = rm_gum_type_b_trapezoidal(1.0, 0.5, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.456435464587638
```

- **Method:** It multiplies the half width by the square root of (1 + beta squared) / 6.

### `type_b_curvilinear_trapezoidal`

**In plain words:** Gives the standard uncertainty for limits that are themselves uncertain by a known amount.
- **Call:**

```c
int32_t rm_gum_type_b_curvilinear_trapezoidal(double half_width, double d, double *out, rm_gum_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | `double` | unit of the quantity | half width `a` of the interval that holds the value | finite, not negative |
| `d` | `double` | unit of the quantity | half of the width of the sloping part | finite, from 0 to `half_width` |
| `out` | `double *` | see Result | the result; written on success | not null |
| `detail` | `rm_gum_error_detail *` | none | optional error detail that you own | may be null |

- **Result:** `out` (`double`). The standard uncertainty, in the unit of the quantity.
- **Errors:** Returns 1 (`invalid_input`) when `half_width` is not finite or is negative, or `d` is outside 0 to `half_width`. Read `detail->field` for the input name and `detail->reason` for the cause; correct that input. Returns 4 (`null_pointer`) when a required pointer is null.
- **Single precision:** `rm_gum_type_b_curvilinear_trapezoidal_f32` has the same arguments with `float` in place of `double`.
- **Example:**

```c
double out;
int32_t status = rm_gum_type_b_curvilinear_trapezoidal(1.0, 0.2, &out, NULL);
printf("%d %.15g\n", status, out);
```

```text
0 0.581186525805423
```

- **Method:** It uses the expected square of a width that is uniform between a-d and a+d, which gives a*sqrt(1/3 + (d/a)^2/9).

## Errors

Every fallible function returns `int32_t`: zero means success. An error with a
C argument position is `kind + 256 * (position + 1)`, where positions start at
zero and count pointers, lengths and contexts separately. Errors without an
argument position return the kind alone. For positioned errors, `(status >> 8) - 1`
recovers the position. A distribution parameter uses the position of the
`distribution` or `inputs` argument, rather than a struct field position.

| Kind | Constant (`RM_GUM_` prefix) | Name / meaning |
|---|---|---|
| 0 | `OK` | `ok`, success |
| 1 | `INVALID_INPUT` | `invalid_input`, core input error |
| 2 | `NO_VALUE` | `no_value`, no representable or valid result |
| 3 | `NO_CONVERGENCE` | `no_convergence`, iteration or buffer limit |
| 4 | `NULL_POINTER` | `null_pointer`, required pointer or callback is null |
| 5 | `PANIC` | `panic`, caught internal panic with `std` |
| 6 | `UNKNOWN_ERROR` | `unknown_error`, unknown core error variant |

`rm_gum_error_kind(status)` extracts the low byte; `rm_gum_error_kind_name(status)`
returns its static NUL-terminated name (`unknown` for an unrecognized kind).
`rm_gum_version()` returns the static NUL-terminated core version.
Do not free or modify either helper's string.

Each fallible call accepts a caller-owned `rm_gum_error_detail *` as its last
argument. Null is allowed and never causes an error. The struct is shared by the
f64 and f32 functions and has size 208 bytes on every supported target:

| Field | C type | Byte offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` repeats the returned status. `set` marks valid numeric fields using
`RM_GUM_DETAIL_EXPECTED` (1), `RM_GUM_DETAIL_FOUND` (2), `RM_GUM_DETAIL_INDEX` (4),
`RM_GUM_DETAIL_EXPECTED_VALUE` (8), `RM_GUM_DETAIL_FOUND_VALUE` (16).
No present error sets a number: `set` is 0 and numeric fields are zero.
`field` holds the core input name, while the status gives its C argument position.
For example, a distribution's `standard_deviation` keeps that name in `field`
but points to the distribution argument in the status. `reason` holds the core
reason, or fixed C text for a null pointer or panic. Both arrays contain
NUL-terminated UTF-8, truncated at a character boundary if necessary.
On success the entire detail struct is zero. Each call in progress needs its own
struct, aligned and writable, with no overlap with any other argument.

Success writes `*out`; an error preserves it. Required pointers must be nonnull,
even for empty slices. Nonnull pointers must be valid and aligned, and slices
must fit within one allocation with byte size at most `isize::MAX`.
Writable buffers and outputs must be disjoint from other arguments. The library
checks nulls, not arbitrary pointer validity or overlap. With `std`, an internal
Rust panic is caught and returns kind 5; this does not make callback unwinding
valid. The library has no stored error state and is thread-safe; callers must
provide separate writable buffers, callback state and detail structs for
concurrent calls.

## Number types

- `rm_gum_<function>` uses `double`; `rm_gum_<function>_f32` uses `float`.
- Sizes and counts are `size_t`. Seeds and random words are `uint64_t`. Dimensions `m` and digit counts are `uint32_t`.

[src/](../src/) and [spec/](../spec/) give the core input domains and errors.

`rm_gum_mc_summary_values` has six number fields: `mean`, `standard_uncertainty`,
`symmetric_low`, `symmetric_high`, `shortest_low`, `shortest_high`.
`rm_gum_mc_result` contains `summary`, `uint64_t trials`, `uint64_t batches` and
`numerical_tolerance`. The corresponding `_f32` structs use `float` fields and a
`rm_gum_mc_summary_values_f32` summary; the counts remain `uint64_t`.

`rm_gum_distribution` contains `double a, b, c` and `int32_t kind` in that order.
`rm_gum_distribution_f32` uses `float` instead of `double`.
Only the parameter fields listed below are read; unused fields are ignored.

| Kind | Constant (`RM_GUM_DIST_` prefix) | `a` | `b` | `c` |
|---|---|---|---|---|
| 0 | `NORMAL` | mean | standard deviation | ignored |
| 1 | `RECTANGULAR` | lower bound | upper bound | ignored |
| 2 | `TRIANGULAR` | lower bound | mode | upper bound |
| 3 | `ARCSINE` | lower bound | upper bound | ignored |
| 4 | `STUDENT_T` | mean | scale | degrees of freedom |

`rm_gum_random_fn` returns a `uint64_t` random word from `void *ctx`.
The caller supplies the source and owns its seed and state.
`rm_gum_model_fn` returns a `double` from `(const double *x, size_t n, void *ctx)`;
`rm_gum_model_fn_f32` uses `float`. It receives `n` readable input values and must
not retain the pointer. Callbacks run on the calling thread and must not unwind
or throw across the boundary. Context pointers may be null when the callback
permits it. A null callback is an error.

Monte Carlo inputs are independent. `RM_GUM_MAX_INPUTS` is 64; a larger input
count is rejected. The caller provides `x` with exactly `inputs_len` elements and
`values` with space for the trials. Fixed Monte Carlo fills the entire values
slice; adaptive Monte Carlo uses it as a capacity and can return
`no_convergence` if it is exhausted. After sampling, `x` holds the last trial's
inputs. Successful summaries sort the completed model values in place (the
completed prefix for adaptive runs). Work buffers retain any core mutations on
error; do not assume that they are restored or fully populated.

`rm_gum_sensitivity_coefficients` and `rm_gum_mixed_derivatives` (also `_f32`)
accept an `rm_gum_taylor_fn` callback and context. They call the Rust derivative
functions with stack work buffers and support up to `RM_GUM_MAX_INPUTS` inputs.
The callback evaluates the model using seeded Taylor arithmetic, returns its
value and writes all nonconstant output coefficients. It must not unwind or
retain pointers. Context may be null. Ordinary numeric callbacks cannot be used.

For sensitivities, callback `x` contains `n` consecutive pairs `(value, derivative)`.
The callback writes one derivative to its `out`. The export writes `c_len` sensitivity
coefficients to `c` (`c_len` must equal `x_len`) and the model value to `out`.

For mixed derivatives, callback `x` contains `n` consecutive blocks of ten Taylor
coefficients, ordered `1, s, t, s², st, t², s³, s²t, st², t³`. The callback writes
the nine nonconstant coefficients (derivatives divided by the relevant factorials).
The export writes ten values to `out`, ordered `value, d_i, d_j, d_ii, d_ij, d_jj,
d_iii, d_iij, d_ijj, d_jjj`. Both direction indices start at zero; equal indices
are allowed. Errors preserve all output buffers. Detail may be null.

The second-order and budget exports also accept Taylor callbacks. Second-order
callbacks use the jet layout; budgets use the dual layout. Stack work supports
up to 64 inputs. Budget `r_len = 0` selects independent inputs.

## Accuracy

The C layer has no formulas. It calls the Rust library and copies each result with the bits of the Rust result. Tests replay recorded calls through the C functions and compare every bit, every status code and every error detail with the Rust library. The largest difference is 0. The validation report of the repository gives the accuracy of each function against high-precision values.

## Release notes

### Unreleased

The C library has no release in a package registry. These changes are in the repository after the last release of the other languages:

- A static and a shared library with a header file.
- 43 functions, each in `f64` and `f32` (names end in `_f32` for `float`).
- C callbacks for models and random sources.
- Optional error details that the caller owns.

See the full [CHANGELOG](https://github.com/ricemath/ricemath-gum/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-gum/issues).

## Technical notes

- `capi/` is a thin layer over the Rust crate. It allocates nothing and keeps no shared state.
- The header declarations are generated from the C boundary with `python3 -I tools/gen_capi.py`. The gate checks the header with `--check`. Do not edit the header by hand.
- For a `no_std` static library, with the target installed, the gate uses:

```sh
cargo rustc --offline --locked -j 2 --release -p ricemath-gum-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
```

- That archive is `target/thumbv7em-none-eabihf/release/libricemath_gum_capi.a`. It has a panic handler that spins on this bare-metal target.
- The core input rules and errors are in [src/](https://github.com/ricemath/ricemath-gum/blob/main/src/) and [spec/](https://github.com/ricemath/ricemath-gum/blob/main/spec/).
- `RM_GUM_MAX_INPUTS` is 64: stack work buffers support up to 64 inputs.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
