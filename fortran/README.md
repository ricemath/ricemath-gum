# ricemath-gum for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-gum/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-gum/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-gum/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-gum/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-gum/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#vb)

## What it does

Every measurement is a little wrong. A ruler, a scale or a sensor never gives the exact value.
This library tells you how wrong a result can be.
You give it the size of the small errors in each measured value and the rule that turns them into a result.
It gives back one number: how far the result can be from the true value.
For example, you measure a box that is 2 m long and 3 m wide, and each side is wrong by about 0.1 m.
The library tells you how wrong the area of 6 square metres can be.
It follows the GUM, the Guide to the Expression of Uncertainty in Measurement, and its Monte Carlo supplement.

The Fortran module `ricemath_gum` calls the C library of `ricemath-gum` through `iso_c_binding`.

## Install

You need gfortran, the Fortran package manager `fpm`, and Rust to build the C library.

```sh
git clone https://github.com/ricemath/ricemath-gum.git
cd ricemath-gum
cargo build --release -p ricemath-gum-capi
cd fortran
fpm run --example example --link-flag "-Wl,--whole-archive $PWD/../target/release/libricemath_gum_capi.a -Wl,--no-whole-archive -ldl -lpthread -lm"
```

The link flag above is for Linux. It puts the whole C library into the program, because `fpm` puts link flags before your object files. In your own `fpm` project, add the module file `fortran/src/ricemath_gum.f90` and use the same link flag.

## Example

```fortran
! The area of a box, 2 m by 3 m. Each side has a standard uncertainty of 0.1 m.
program example
  use, intrinsic :: iso_c_binding
  use ricemath_gum
  implicit none
  real(c_double) :: c(2), u(2), u_c, u_expanded, y
  type(rm_gum_error_detail) :: detail
  integer(c_int32_t) :: status

  y = 2.0_c_double * 3.0_c_double
  ! How much the area changes for one unit of each side: 3 m and 2 m.
  c = [3.0_c_double, 2.0_c_double]
  u = [0.1_c_double, 0.1_c_double]
  status = gum_combined_standard_uncertainty(c, 2_c_size_t, u, 2_c_size_t, u_c, detail)
  if (status /= 0) error stop 'combined_standard_uncertainty failed'
  ! 95 % range with 50 degrees of freedom.
  status = gum_expanded_uncertainty(u_c, 0.95_c_double, 50.0_c_double, u_expanded, detail)
  if (status /= 0) error stop 'expanded_uncertainty failed'
  print '(a,f0.1,a)', 'area: ', y, ' square metres'
  print '(a,f6.4)', 'standard uncertainty: ', u_c
  print '(a,f6.4)', '95 % range: plus or minus ', u_expanded

  ! A wrong input gives an error status. The program keeps running.
  status = gum_normal_quantile(2.0_c_double, y, detail)
  if (status /= 0) then
    print '(a,a)', 'kind: ', gum_error_kind_name(status)
    print '(a,a)', 'argument: ', gum_detail_text(detail%field)
    print '(a,a)', 'reason: ', gum_detail_text(detail%reason)
  end if
end program example
```

Output:

```text
area: 6.0 square metres
standard uncertainty: 0.3606
95 % range: plus or minus 0.7242
kind: invalid_input
argument: p
reason: must be finite and strictly between 0 and 1
```

## How to read an error

Each function returns a status, an `integer(c_int32_t)`. The value 0 (`RM_GUM_OK`) means success.
A wrong input does not stop your program.

- `gum_error_kind(status)` gives the kind: `RM_GUM_INVALID_INPUT`, `RM_GUM_NO_VALUE`, `RM_GUM_NO_CONVERGENCE`, `RM_GUM_NULL_POINTER`, `RM_GUM_PANIC` or `RM_GUM_UNKNOWN_ERROR`.
- `gum_error_kind_name(status)` gives the name of the kind as text.
- The last argument `detail`, a `type(rm_gum_error_detail)`, says more. Read `gum_detail_text(detail%field)` for the input that is wrong and `gum_detail_text(detail%reason)` for the reason.

The example above shows an error.

## Functions

Each function has the name `gum_` followed by the name below. Use real values of kind `c_double` for double precision, or `c_float` for single precision.
An argument `out` receives the result. An argument that ends in `_len` is the number of values of the list before it, of kind `c_size_t`.
The unit is yours: an uncertainty has the unit of its quantity.
The function `gum_version()` returns the version of the C library as text.

### normal_cdf

```fortran
status = gum_normal_cdf(z, out, detail)
```

**In plain words:** Tells you how likely it is that a normal value is at or below a given number. The number is counted in standard deviations from the mean.

**Inputs:**
- `z`: the value, in standard deviations, with no unit. It can be any number, and it can be infinity. It cannot be NaN.

**Result:** The cumulative probability, from 0 to 1.

**It fails when:** `z` is NaN.

### normal_quantile

```fortran
status = gum_normal_quantile(p, out, detail)
```

**In plain words:** Tells you which value has a given share of the normal values below it. It is the opposite of `normal_cdf`.

**Inputs:**
- `p`: the cumulative probability, with no unit. It must be finite and strictly between 0 and 1.

**Result:** The value, in standard deviations, with no unit.

**It fails when:** `p` is not finite, or is 0 or 1 or outside that range.

### student_t_cdf

```fortran
status = gum_student_t_cdf(t, nu, out, detail)
```

**In plain words:** Tells you how likely it is that a Student t value is at or below a given number. Use it when you have little data.

**Inputs:**
- `t`: the value, with no unit. It must not be NaN.
- `nu`: the degrees of freedom, with no unit. It must be finite and greater than 0. It can be a fraction.

**Result:** The cumulative probability, from 0 to 1.

**It fails when:** `t` is NaN, `nu` is not finite, `nu` is zero or negative, or the calculation does not converge.

### student_t_quantile

```fortran
status = gum_student_t_quantile(p, nu, out, detail)
```

**In plain words:** Tells you which Student t value has a given share of the values below it. It is the opposite of `student_t_cdf`.

**Inputs:**
- `p`: the cumulative probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be finite and greater than 0.

**Result:** The t value, with no unit.

**It fails when:** `p` is outside 0 to 1, `nu` is not finite or is not positive, or the calculation does not converge.

### coverage_factor

```fortran
status = gum_coverage_factor(p, nu, out, detail)
```

**In plain words:** Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. Use 0.95 for the usual range of 95 in 100.

**Inputs:**
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity selects the normal distribution.

**Result:** The coverage factor k, with no unit.

**It fails when:** `p` is outside 0 to 1 or is not finite, `nu` is NaN or is not positive, or the calculation does not converge.

### expanded_uncertainty

```fortran
status = gum_expanded_uncertainty(u_c, p, nu, out, detail)
```

**In plain words:** Tells you the wide range around your result that holds the true value with the chance you want. It is the number that you report with a result.

**Inputs:**
- `u_c`: the combined standard uncertainty, in the unit of the result. It must be finite and not negative.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity is allowed.

**Result:** The expanded uncertainty, in the unit of the result.

**It fails when:** `u_c` is negative or not finite, `p` is outside 0 to 1, or `nu` is NaN or not positive.

### coverage_probability

```fortran
status = gum_coverage_probability(k, nu, out, detail)
```

**In plain words:** Tells you how likely it is that the true value is inside a range of a given width. It is the opposite of `coverage_factor`.

**Inputs:**
- `k`: the coverage factor, with no unit. It must not be negative. Infinity is allowed.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity is allowed.

**Result:** The coverage probability, from 0 to 1. A `k` of infinity gives 1.

**It fails when:** `k` is negative or NaN, or `nu` is NaN or not positive.

### type_b_degrees_of_freedom

```fortran
status = gum_type_b_degrees_of_freedom(relative_uncertainty, out, detail)
```

**In plain words:** Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. You say how sure you are of that uncertainty.

**Inputs:**
- `relative_uncertainty`: how uncertain the uncertainty itself is, as a fraction with no unit. It must be finite and not negative. A value of 0.25 means 25 percent.

**Result:** The degrees of freedom, with no unit. A value of 0 gives infinity.

**It fails when:** the input is not finite or is negative, or the result is too large to store.

### combined_standard_uncertainty

```fortran
status = gum_combined_standard_uncertainty(c, c_len, u, u_len, out, detail)
```

**In plain words:** Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. Use it when the inputs are not linked to each other.

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite. The list must have at least one value.
- `u`: the standard uncertainties of the inputs, in the unit of each input. Each must be finite and not negative. The list must be as long as `c`.

**Result:** The combined standard uncertainty, in the unit of the result.

**It fails when:** an input is not finite (NaN or infinity), a standard uncertainty is negative, a list is empty, or the lists have different lengths.

### combined_standard_uncertainty_correlated

```fortran
status = gum_combined_standard_uncertainty_correlated(c, c_len, u, u_len, r, r_len, out, detail)
```

**In plain words:** Tells you how uncertain a result is when some inputs are linked to each other. You give the strength of each link as a correlation number.

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative.
- `r`: the correlation matrix, with no unit, as a flat list row by row. It must hold n times n values. Each value is from -1 to 1, the matrix is symmetric, and the diagonal is 1.

**Result:** The combined standard uncertainty, in the unit of the result.

**It fails when:** an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is not 1, a value is outside -1 to 1, or the matrix gives a negative variance.

### combined_standard_uncertainty_covariance

```fortran
status = gum_combined_standard_uncertainty_covariance(c, c_len, v, v_len, out, detail)
```

**In plain words:** Tells you how uncertain a result is when you know the covariance table of the inputs. Use it when you have covariances and not correlations.

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `v`: the covariance matrix as a flat list row by row, in the product of the units of the two inputs. It must hold n times n values. It is symmetric, and the diagonal values are not negative.

**Result:** The combined standard uncertainty, in the unit of the result.

**It fails when:** an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is negative, or the matrix gives a negative variance.

### effective_degrees_of_freedom

```fortran
status = gum_effective_degrees_of_freedom(c, c_len, u, u_len, nu, nu_len, out, detail)
```

**In plain words:** Tells you how much data supports the final uncertainty. You need it to choose the right coverage factor when some inputs come from few measurements.

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative.
- `nu`: the degrees of freedom of each input, with no unit. Each must be greater than 0. Infinity is allowed.

**Result:** The effective degrees of freedom, with no unit. It can be infinity.

**It fails when:** an input is not finite (except infinity in `nu`), a standard uncertainty is negative, a degrees-of-freedom value is zero or negative, a list is empty or has the wrong length, or all contributions are zero.

### uniform_open

```fortran
status = gum_uniform_open(bits, out, detail)
```

**In plain words:** Turns random bits into a random number between 0 and 1. The number is never exactly 0 and never exactly 1.

**Inputs:**
- `bits`: 64 random bits as an unsigned integer. Any value is allowed.

**Result:** A number strictly between 0 and 1, with no unit.

**It fails when:** it never fails.

### mc_summary

```fortran
status = gum_mc_summary(values, values_len, p, out, detail)
```

**In plain words:** Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. Use it when you ran the trials yourself.

**Inputs:**
- `values`: the model values of all trials, in the unit of the result. Each must be finite. The function sorts the list in place. You need enough values for the chosen `p`.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.

**Result:** The mean, the standard uncertainty, and the ends of the symmetric range and of the shortest range.

**It fails when:** a value is not finite, `p` is outside 0 to 1, or the list is too short for `p`. `out` is a `type(rm_gum_mc_summary_values)`.

### sample

```fortran
status = gum_sample(distribution, rng, rng_ctx, out, detail)
```

**In plain words:** Draws one random value from a distribution that you describe. Use it to try one possible value of an input.

**Inputs:**
- `distribution`: one of normal (mean and standard deviation), rectangular (lower and upper), triangular (lower, mode and upper), arcsine (lower and upper) or Student t (mean, scale and degrees of freedom). The numbers are in the unit of the quantity.
- `rng`: your random source, a `bind(c)` function passed with `c_funloc`. It takes `ctx` and returns 64 random bits (`c_int64_t`).
- `rng_ctx`: a `c_ptr` that the library passes to your random source, for example the address of its state.

**Result:** One random value, in the unit of the quantity.

**It fails when:** a number is not finite, a standard deviation or scale is negative, `upper` is not greater than `lower`, the mode is outside the bounds, the degrees of freedom are not positive, or a gamma draw does not converge.

### monte_carlo_fixed

```fortran
status = gum_monte_carlo_fixed(model, model_ctx, inputs, inputs_len, rng, rng_ctx, p, x, x_len, values, values_len, out, detail)
```

**In plain words:** Finds the uncertainty of a result by trying a fixed number of random inputs. Use it when the simple method does not fit your model.

**Inputs:**
- `model`: your model, a `bind(c)` function passed with `c_funloc`. It takes the values `x`, their count `n` (`c_size_t`) and `ctx`.
- `inputs`: one `type(rm_gum_distribution)` for each input. The list must have at least one value. The inputs are independent.
- `rng`: your random source, a `bind(c)` function passed with `c_funloc`. It takes `ctx` and returns 64 random bits (`c_int64_t`).
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `x`: a work list as long as `inputs`.
- `values`: a list for the model values. Its length is the number of trials.
- `model_ctx`: a `c_ptr` that the library passes to your model. Use `c_null_ptr` when the model needs no data.
- `rng_ctx`: a `c_ptr` that the library passes to your random source, for example the address of its state.

**Result:** A summary with the mean, the standard uncertainty and the ranges, in the unit of the result.

**It fails when:** `inputs` is empty, a list has the wrong length, `p` is outside 0 to 1, a distribution is not valid, the model gives a value that is not finite, or `values` is too short for `p`. `out` is a `type(rm_gum_mc_summary_values)`.

### monte_carlo_adaptive

```fortran
status = gum_monte_carlo_adaptive(model, model_ctx, inputs, inputs_len, rng, rng_ctx, p, significant_digits, x, x_len, values, values_len, out, detail)
```

**In plain words:** Finds the uncertainty by trying batches of random inputs until the answer is stable. Use it when you do not know how many trials you need.

**Inputs:**
- `model`: your model, a `bind(c)` function passed with `c_funloc`. It takes the values `x`, their count `n` (`c_size_t`) and `ctx`.
- `inputs`: one `type(rm_gum_distribution)` for each input. The list must have at least one value.
- `rng`: your random source, a `bind(c)` function passed with `c_funloc`. It takes `ctx` and returns 64 random bits (`c_int64_t`).
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `significant_digits`: how many digits must be stable, from 1 to 15.
- `x`: a work list as long as `inputs`.
- `values`: a list for the model values. Its length is the most trials the run can make.
- `model_ctx`: a `c_ptr` that the library passes to your model. Use `c_null_ptr` when the model needs no data.
- `rng_ctx`: a `c_ptr` that the library passes to your random source, for example the address of its state.

**Result:** The summary, the number of trials, the number of batches and the numerical tolerance.

**It fails when:** `inputs` is empty, a list has the wrong length, `p` is outside 0 to 1, `significant_digits` is outside 1 to 15, a distribution is not valid, the model gives a value that is not finite, or `values` is too short to reach the stable answer. `out` is a `type(rm_gum_mc_result)`.

### sensitivity_coefficients

```fortran
status = gum_sensitivity_coefficients(model, model_ctx, x, x_len, c, c_len, out, detail)
```

**In plain words:** Tells you how much the result changes when you change one input a little. It does this for every input, and it also gives you the result itself. You write the model one time and the library does the rest.

**Inputs:**
- `model`: your model, a `bind(c)` function passed with `c_funloc`, with the arguments `x`, `n` (`c_size_t`, by value), `ctx` (by value) and `d`. The list `x` holds 2 numbers for each input: its value and its rate of change. Return the model value and put the rate of change of the result in `d(1)`.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `c`: an output list, as long as `x`. The function writes the coefficients here.
- `model_ctx`: a `c_ptr` that the library passes to your model. Use `c_null_ptr` when the model needs no data.

**Result:** The value of the model at `x`, in the unit of the result. The function also fills `c`.

**It fails when:** an input is not finite, `x` is empty, a buffer has the wrong length, or the model gives a value that is not finite. A model can have at most 64 inputs.

### mixed_derivatives

```fortran
status = gum_mixed_derivatives(model, model_ctx, x, x_len, i, j, out, detail)
```

**In plain words:** Tells you how the result changes when you change two inputs together. You need it when the first-order sensitivities are not enough.

**Inputs:**
- `model`: your model, a `bind(c)` function passed with `c_funloc`, with the arguments `x`, `n` (`c_size_t`, by value), `ctx` (by value) and `d`. The list `x` holds 10 numbers for each input: its value, its rate of change in a first direction `s`, its rate of change in a second direction `t`, then 7 zeros. Return the model value and put in `d(1:9)` the coefficients of `s`, `t`, `s*s`, `s*t`, `t*t`, `s*s*s`, `s*s*t`, `s*t*t` and `t*t*t` of the result.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `i`: the index of the first input, from 0 to the length of `x` minus 1.
- `j`: the index of the second input, from 0 to the length of `x` minus 1.
- `model_ctx`: a `c_ptr` that the library passes to your model. Use `c_null_ptr` when the model needs no data.

**Result:** The value of the model and its derivatives up to order three along the two chosen inputs.

**It fails when:** an input is not finite, `x` is empty, `i` or `j` is not less than the length of `x`, the work list has the wrong length, or the model gives a value that is not finite. A model can have at most 64 inputs.

### coverage_factor_trapezoidal

```fortran
status = gum_coverage_factor_trapezoidal(p, beta, out, detail)
```

**In plain words:** Gives the coverage factor for an input that follows a symmetric trapezoid distribution. Use it when the limits of the input are known but its shape is not a bell.

**Inputs:**
- `p`: the coverage probability, with no unit. It must be greater than 0 and less than 1.
- `beta`: the ratio of the flat top to the full base, with no unit. It must be from 0 to 1.

**Result:** The coverage factor, with no unit.

### coverage_probability_trapezoidal

```fortran
status = gum_coverage_probability_trapezoidal(k, beta, out, detail)
```

**In plain words:** Tells you how likely a value of a symmetric trapezoid distribution is to fall within a given number of standard deviations of the centre.

**Inputs:**
- `k`: the coverage factor, with no unit. It must be finite and not negative.
- `beta`: the ratio of the flat top to the full base, with no unit. It must be from 0 to 1.

**Result:** The coverage probability, with no unit, from 0 to 1.

### coverage_factor_arcsine

```fortran
status = gum_coverage_factor_arcsine(p, out, detail)
```

**In plain words:** Gives the coverage factor for an input that follows an arcsine (U-shaped) distribution, for example a value that swings between two limits.

**Inputs:**
- `p`: the coverage probability, with no unit. It must be greater than 0 and less than 1.

**Result:** The coverage factor, with no unit.

### type_b_rectangular

```fortran
status = gum_type_b_rectangular(half_width, out, detail)
```

**In plain words:** Turns the limits of a value into a standard uncertainty when every value between the limits is equally likely.

**Inputs:**
- `half_width`: the distance from the centre to a limit, in the unit of the quantity. It must be finite and not negative.

**Result:** The standard uncertainty, in the unit of the half-width.

### type_b_triangular

```fortran
status = gum_type_b_triangular(half_width, out, detail)
```

**In plain words:** Turns the limits of a value into a standard uncertainty when values near the centre are more likely than values near the limits.

**Inputs:**
- `half_width`: the distance from the centre to a limit, in the unit of the quantity. It must be finite and not negative.

**Result:** The standard uncertainty, in the unit of the half-width.

### type_b_arcsine

```fortran
status = gum_type_b_arcsine(half_width, out, detail)
```

**In plain words:** Turns the limits of a value into a standard uncertainty when the value swings between the limits and is most often near them.

**Inputs:**
- `half_width`: the distance from the centre to a limit, in the unit of the quantity. It must be finite and not negative.

**Result:** The standard uncertainty, in the unit of the half-width.

### type_b_trapezoidal

```fortran
status = gum_type_b_trapezoidal(half_width, beta, out, detail)
```

**In plain words:** Turns the limits of a value into a standard uncertainty when the distribution is a trapezoid: flat in the middle and sloped at the ends.

**Inputs:**
- `half_width`: the distance from the centre to a limit, in the unit of the quantity. It must be finite and not negative.
- `beta`: the ratio of the flat half-width to the full half-width, with no unit. It must be from 0 to 1.

**Result:** The standard uncertainty, in the unit of the half-width.

### type_b_curvilinear_trapezoidal

```fortran
status = gum_type_b_curvilinear_trapezoidal(half_width, d, out, detail)
```

**In plain words:** Turns the limits of a value into a standard uncertainty when the limits themselves are not exact, as for a volume that depends on temperature.

**Inputs:**
- `half_width`: the half-width of the outer limits, in the unit of the quantity. It must be finite and not negative.
- `d`: how much the limits can move, in the same unit. It must be from 0 to the half-width.

**Result:** The standard uncertainty, in the unit of the half-width.

### relative_uncertainty_power_model

```fortran
status = gum_relative_uncertainty_power_model(p, p_len, x, x_len, u, u_len, out, detail)
```

**In plain words:** Gives the relative uncertainty of a result that is a product of inputs, each raised to a power. Use it for rules such as area = length times width.

**Inputs:**
- `p`: the exponent of each input, with no unit. Each must be finite.
- `x`: the values of the inputs, in their own units. Each must be finite and not zero.
- `u`: the standard uncertainties of the inputs, in the unit of each input. Each must be finite and not negative.

**Result:** The relative uncertainty of the result, with no unit.

### type_a_covariance_of_means

```fortran
status = gum_type_a_covariance_of_means(x, x_len, y, y_len, out, detail)
```

**In plain words:** Tells you how the means of two series of paired observations vary together.

**Inputs:**
- `x`: the first series of observations, in their own unit. Each must be finite. You need at least 2.
- `y`: the second series, in its own unit. It must have as many values as `x`.

**Result:** The covariance of the two means, in the product of the two units.

### type_a_correlation

```fortran
status = gum_type_a_correlation(x, x_len, y, y_len, out, detail)
```

**In plain words:** Tells you how strongly two series of paired observations are linked, as a number from -1 to 1.

**Inputs:**
- `x`: the first series of observations, in their own unit. Each must be finite. You need at least 2.
- `y`: the second series, in its own unit. It must have as many values as `x`.

**Result:** The correlation, with no unit, from -1 to 1.

### coverage_region_probability

```fortran
status = gum_coverage_region_probability(k, m, out, detail)
```

**In plain words:** Tells you how likely the true values of several outputs are to be inside a round region around the estimate, when the outputs follow a normal distribution.

**Inputs:**
- `k`: the radius of the region, in standard deviations, with no unit. It must be finite and not negative.
- `m`: the number of outputs, with no unit. It must be 1 or more.

**Result:** The probability, with no unit, from 0 to 1.

### coverage_region_factor

```fortran
status = gum_coverage_region_factor(p, m, out, detail)
```

**In plain words:** Gives the radius of the round region that holds a chosen share of the likely values of several outputs.

**Inputs:**
- `p`: the coverage probability, with no unit. It must be greater than 0 and less than 1.
- `m`: the number of outputs, with no unit. It must be 1 or more.

**Result:** The radius `k`, in standard deviations, with no unit.

### uncertainty_contributions

```fortran
status = gum_uncertainty_contributions(c, c_len, u, u_len, contributions, contributions_len, out, detail)
```

**In plain words:** Tells you how much each input adds to the combined uncertainty, in the unit of the result.

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `u`: the standard uncertainties of the inputs, in the unit of each input. Each must be finite and not negative.
- `out`: the buffer for the answer. Unit: none. It must be as long as `c`.

**Result:** The combined standard uncertainty, in the unit of the result. It also writes the absolute contribution of each input into `out`.

### contribution_shares

```fortran
status = gum_contribution_shares(c, c_len, u, u_len, contributions, contributions_len, out, detail)
```

**In plain words:** Tells you what share of the total variance each input causes, so you can see which input to improve first.

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `u`: the standard uncertainties of the inputs, in the unit of each input. Each must be finite and not negative.
- `out`: the buffer for the answer. Unit: none. It must be as long as `c`.

**Result:** The combined standard uncertainty, in the unit of the result. It also writes the share of each input into `out`, with no unit. The shares add up to 1.

### output_covariance

```fortran
status = gum_output_covariance(c, c_len, m, v, v_len, covariance, covariance_len, out, detail)
```

**In plain words:** Tells you how several results vary together, when you know how each result changes with each input and how the inputs vary together.

**Inputs:**
- `c`: the sensitivity matrix: `m` rows, one row for each result, in the unit of the result per unit of each input. Each value must be finite.
- `m`: the number of results, with no unit. It must be 1 or more.
- `v`: the covariance matrix of the inputs, in the product of the input units. It must be square and symmetric.
- `out`: the buffer for the answer. Unit: none. It must hold `m*m` values.

**Result:** No value. It writes the output covariance matrix into `out`, row by row, in the product of the result units.

### output_correlation

```fortran
status = gum_output_correlation(u_y, u_y_len, m, correlation, correlation_len, out, detail)
```

**In plain words:** Turns a covariance matrix of results into a correlation matrix, so you can see how strongly the results are linked.

**Inputs:**
- `u_y`: the covariance matrix of the results, in the product of the result units. It must be square, with `m*m` values and no negative diagonal value.
- `m`: the number of results, with no unit. It must be 1 or more.
- `out`: the buffer for the answer. Unit: none. It must hold `m*m` values.

**Result:** No value. It writes the correlation matrix into `out`, with no unit. Each value is between -1 and 1.

### type_a_evaluation

```fortran
status = gum_type_a_evaluation(values, values_len, out, detail)
```

**In plain words:** Finds the best value and its uncertainty from repeated measurements of the same thing.

**Inputs:**
- `values`: the repeated observations, in their own unit. Each must be finite. You need at least 2.

**Result:** A record with the mean, the sample standard deviation, the standard uncertainty of the mean (the deviation divided by the square root of n) and the degrees of freedom (n - 1, with no unit).

### gum_validation

```fortran
status = gum_gum_validation(y, u_expanded, low, high, u_mc, significant_digits, out, detail)
```

**In plain words:** Checks the answer of the GUM method against the answer of a Monte Carlo run. It tells you if the two agree.

**Inputs:**
- `y`: the estimate of the GUM method, in the unit of the result. It must be finite.
- `u_expanded`: the expanded uncertainty of the GUM method, in the unit of the result. It must be finite and not negative.
- `low`: the low end of the Monte Carlo interval, in the unit of the result. It must be finite.
- `high`: the high end of the Monte Carlo interval, in the unit of the result. It must be finite.
- `u_mc`: the standard uncertainty of the Monte Carlo run, in the unit of the result. It must be finite and greater than 0.
- `significant_digits`: how many digits of the uncertainty you report, with no unit. It must be from 1 to 6.

**Result:** A record with `d_low` and `d_high` (the differences of the interval ends), `delta` (the allowed difference) and `passed` (true when both differences are not greater than `delta`).

### mc_multivariate_summary

```fortran
status = gum_mc_multivariate_summary(values, values_len, m, estimate, estimate_len, covariance, covariance_len, out, detail)
```

**In plain words:** Finds the mean and the covariance of several outputs from the trials of a Monte Carlo run.

**Inputs:**
- `values`: the trials, row by row: each row holds the `m` outputs of one trial. Unit: none. Each must be finite.
- `m`: the number of outputs, with no unit. It must be 1 or more.
- `estimate`: the buffer for the means. Unit: none. It must hold `m` values.
- `covariance`: the buffer for the covariance matrix. Unit: none. It must hold `m*m` values.

**Result:** No value. It writes the means into `estimate` and the sample covariance matrix into `covariance`, in the units of the outputs.

### mc_coverage_region_factor

```fortran
status = gum_mc_coverage_region_factor(values, values_len, m, estimate, estimate_len, covariance, covariance_len, p, work, work_len, out, detail)
```

**In plain words:** Finds the radius of the region that holds a chosen share of the Monte Carlo trials of several outputs.

**Inputs:**
- `values`: the trials, row by row: each row holds the `m` outputs of one trial. Unit: none. Each must be finite.
- `m`: the number of outputs, with no unit. It must be 1 or more.
- `estimate`: the means of the outputs. Unit: none. It must hold `m` values.
- `covariance`: the covariance matrix of the outputs. Unit: none. It must hold `m*m` values.
- `p`: the coverage probability, with no unit. It must be greater than 0 and less than 1.
- `work`: the buffer for the work. Unit: none. Its length must be `m*m` plus the number of trials.

**Result:** The radius of the region, with no unit.

### second_order_standard_uncertainty

```fortran
status = gum_second_order_standard_uncertainty(model, model_ctx, x, x_len, u, u_len, out, detail)
```

**In plain words:** Tells you how uncertain a result is when the model bends a lot. The simple method can be too small then. Use this one when the inputs are independent and follow the normal distribution.

**Inputs:**
- `model`: your model, a `bind(c)` function passed with `c_funloc`, with the arguments `x`, `n` (`c_size_t`, by value), `ctx` (by value) and `d`. The list `x` holds 10 numbers for each input: its value, its rate of change in a first direction `s`, its rate of change in a second direction `t`, then 7 zeros. Return the model value and put in `d(1:9)` the coefficients of `s`, `t`, `s*s`, `s*t`, `t*t`, `s*s*s`, `s*s*t`, `s*t*t` and `t*t*t` of the result.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative. The list must be as long as `x`.
- `model_ctx`: a `c_ptr` that the library passes to your model. Use `c_null_ptr` when the model needs no data.

**Result:** The combined standard uncertainty with second-order terms, in the unit of the result.

**It fails when:** an input is not finite, a list is empty or has the wrong length, a standard uncertainty is negative, or the result is not a real number. A model can have at most 64 inputs.

### uncertainty_budget

```fortran
status = gum_uncertainty_budget(model, model_ctx, x, x_len, u, u_len, nu, nu_len, r, r_len, p, c, c_len, out, detail)
```

**In plain words:** Does the whole job in one call. It finds the result, its uncertainty and the range to report. Use it when you want one answer and not each step.

**Inputs:**
- `model`: your model, a `bind(c)` function passed with `c_funloc`, with the arguments `x`, `n` (`c_size_t`, by value), `ctx` (by value) and `d`. The list `x` holds 2 numbers for each input: its value and its rate of change. Return the model value and put the rate of change of the result in `d(1)`.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative.
- `nu`: the degrees of freedom of each input, with no unit. Each must be greater than 0. Infinity is allowed.
- `r`: the correlation matrix, as a flat list row by row. Give `r_len` 0 for no matrix. If you give it, every `nu` must be infinity.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `c`: an output list, as long as `x`, for the sensitivity coefficients.
- `model_ctx`: a `c_ptr` that the library passes to your model. Use `c_null_ptr` when the model needs no data.

**Result:** The result `y`, the combined standard uncertainty, the effective degrees of freedom, the coverage factor and the expanded uncertainty.

**It fails when:** any step below it fails, or when you give a correlation matrix and a finite degrees-of-freedom value. `out` holds 5 values: the result, the combined standard uncertainty, the effective degrees of freedom, the coverage factor and the expanded uncertainty. A model can have at most 64 inputs.

### monte_carlo_fixed_correlated

```fortran
status = gum_monte_carlo_fixed_correlated(model, model_ctx, mean, mean_len, v, v_len, rng, rng_ctx, p, work, work_len, values, values_len, out, detail)
```

**In plain words:** Runs a Monte Carlo simulation for inputs that are linked, and gives the mean, the uncertainty and a coverage interval of the result.

**Inputs:**
- `mean`: the mean of each input, in its own unit. Each must be finite.
- `v`: the covariance matrix of the inputs, in the product of the input units.
- `p`: the coverage probability, with no unit. It must be greater than 0 and less than 1.
- `work`: the buffer for the work. It has no unit.
- `values`: the buffer for the model values. Unit: none. Its length is the number of trials.
- `model`: your model, a `bind(c)` function passed with `c_funloc`. It takes the values `x`, their count `n` (`c_size_t`) and `ctx`.
- `model_ctx`: a `c_ptr` that the library passes to your model. Use `c_null_ptr` when the model needs no data.
- `rng`: your random source, a `bind(c)` function passed with `c_funloc`. It takes `ctx` and returns 64 random bits (`c_int64_t`).
- `rng_ctx`: a `c_ptr` that the library passes to your random source, for example the address of its state.

**Result:** A summary with the mean, the standard uncertainty, the symmetric interval and the shortest interval of the result, in the unit of the result. `out` is a `type(rm_gum_mc_summary_values)`.

### conformity_probability

**In plain words:** Tells you how likely it is that the true value is inside a tolerance, given a measured value and its standard uncertainty.

```fortran
status = gum_conformity_probability(y, u, nu, lower, upper, out, detail)
```

**Inputs:**
- `y`: the measured value.
- `u`: the standard uncertainty, in the unit of `y`. It must be finite and greater than 0.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Use infinity for the normal distribution.
- `lower`, `upper`: the tolerance limits, in the unit of `y`. `lower` must be below `upper`. A limit of minus or plus infinity is one-sided.

Real arguments are `real(c_double)` or `real(c_float)`; the kind picks the function. A limit that is NaN is absent. A list is passed with its length (`_len`, `integer(c_size_t)`).

**Result:** The probability, from 0 to 1.

**It fails when:** `y` or `u` is not finite, `u` is 0 or negative, `nu` is NaN or not above 0, or `lower` is NaN or not below `upper`. The status is not 0; `detail` names the input.

### nonconformance_probability

**In plain words:** Tells you how likely it is that the true value is outside a tolerance.

```fortran
status = gum_nonconformance_probability(y, u, nu, lower, upper, out, detail)
```

**Inputs:**
- `y`: the measured value.
- `u`: the standard uncertainty, in the unit of `y`. It must be finite and greater than 0.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Use infinity for the normal distribution.
- `lower`, `upper`: the tolerance limits, in the unit of `y`. `lower` must be below `upper`. A limit of minus or plus infinity is one-sided.

Real arguments are `real(c_double)` or `real(c_float)`; the kind picks the function. A limit that is NaN is absent. A list is passed with its length (`_len`, `integer(c_size_t)`).

**Result:** The probability, from 0 to 1.

**It fails when:** The same as for `conformity_probability`: `y` or `u` is not finite, `u` is 0 or negative, `nu` is NaN or not above 0, or `lower` is NaN or not below `upper`. The status is not 0; `detail` names the input.

### acceptance_limits

**In plain words:** Gives the range of measured values for which the conformity probability is at least a chosen value.

```fortran
status = gum_acceptance_limits(lower, upper, u, min_probability, out, detail)
```

**Inputs:**
- `lower`, `upper`: the tolerance limits. A limit of minus or plus infinity is one-sided.
- `u`: the standard uncertainty, in the unit of the limits. It must be finite and greater than 0.
- `min_probability`: with no unit, strictly between 0 and 1.

Real arguments are `real(c_double)` or `real(c_float)`; the kind picks the function. A limit that is NaN is absent. A list is passed with its length (`_len`, `integer(c_size_t)`).

**Result:** The two acceptance limits, `(A_L, A_U)`. `out` holds 2 values in this order: `lower`, `upper`.

**It fails when:** `lower` is NaN or not below `upper`, `u` is not valid, `min_probability` is outside 0 to 1, or no measured value reaches the probability. The status is not 0; `detail` names the input.

### guard_band_simple

**In plain words:** Gives the width of a guard band as a multiple of the expanded uncertainty.

```fortran
status = gum_guard_band_simple(expanded_uncertainty, multiplier, out, detail)
```

**Inputs:**
- `expanded_uncertainty`: finite and at least 0, in the unit of the measurand.
- `multiplier`: finite, with no unit. A negative value relaxes the acceptance.

Real arguments are `real(c_double)` or `real(c_float)`; the kind picks the function.

**Result:** The width `w = multiplier * expanded_uncertainty`.

**It fails when:** `expanded_uncertainty` is negative or not finite, or `multiplier` is not finite. The status is not 0; `detail` names the input.

### acceptance_limits_guarded

**In plain words:** Moves each tolerance limit inward by a guard band width.

```fortran
status = gum_acceptance_limits_guarded(lower, upper, w, out, detail)
```

**Inputs:**
- `lower`, `upper`: the tolerance limits.
- `w`: the guard band width, finite, in the unit of the limits. Negative widens the interval.

Real arguments are `real(c_double)` or `real(c_float)`; the kind picks the function. A limit that is NaN is absent. A list is passed with its length (`_len`, `integer(c_size_t)`).

**Result:** The pair `(lower + w, upper - w)`. `out` holds 2 values in this order: `lower`, `upper`.

**It fails when:** `lower` is NaN or not below `upper`, `w` is not finite, or `w` is so large that no interval is left. The status is not 0; `detail` names the input.

### conformity_decision

**In plain words:** Says accept or reject for a measured value by a chosen rule, and gives the conformity probability.

```fortran
status = gum_conformity_decision(y, u, lower, upper, rule, parameter, out_decision, out_probability, detail)
```

**Inputs:**
- `y`, `u`, `lower`, `upper`: as in `conformity_probability`, with the normal distribution.
- `rule`: the integer code 0 (simple acceptance), 1 (guard band) or 2 (minimum probability).
- `parameter`: the width `w` for the guard band, or the probability `p` for the minimum probability. The simple rule does not use it.

Real arguments are `real(c_double)` or `real(c_float)`; the kind picks the function. A limit that is NaN is absent. A list is passed with its length (`_len`, `integer(c_size_t)`).

**Result:** `out_decision` is 0 for accept or 1 for reject. `out_probability` is the conformity probability.

**It fails when:** An input of `conformity_probability` is not valid, `w` is not finite, or `p` is outside 0 to 1. The status is not 0; `detail` names the input.

### measurement_capability_index

**In plain words:** Gives the tolerance width divided by four standard uncertainties.

```fortran
status = gum_measurement_capability_index(lower, upper, u, out, detail)
```

**Inputs:**
- `lower`, `upper`: finite tolerance limits, `lower` below `upper`.
- `u`: the standard uncertainty. It must be finite and greater than 0.

Real arguments are `real(c_double)` or `real(c_float)`; the kind picks the function. A limit that is NaN is absent. A list is passed with its length (`_len`, `integer(c_size_t)`).

**Result:** `(upper - lower) / (4 u)`, with no unit.

**It fails when:** A limit is not finite, `lower` is not below `upper`, or `u` is not valid. The status is not 0; `detail` names the input.

### test_uncertainty_ratio

**In plain words:** Gives the tolerance width divided by two expanded uncertainties.

```fortran
status = gum_test_uncertainty_ratio(lower, upper, expanded_uncertainty, out, detail)
```

**Inputs:**
- `lower`, `upper`: finite tolerance limits, `lower` below `upper`.
- `expanded_uncertainty`: finite and greater than 0.

Real arguments are `real(c_double)` or `real(c_float)`; the kind picks the function. A limit that is NaN is absent. A list is passed with its length (`_len`, `integer(c_size_t)`).

**Result:** `(upper - lower) / (2 U)`, with no unit.

**It fails when:** A limit is not finite, `lower` is not below `upper`, or `expanded_uncertainty` is not valid. The status is not 0; `detail` names the input.

### consumer_risk

**In plain words:** Gives the chance that an item is out of tolerance and still accepted.

```fortran
status = gum_consumer_risk(y0, u0, lower, upper, a_lower, a_upper, u_m, out, detail)
```

**Inputs:**
- `y0`, `u0`: the mean and standard deviation of the true values of the items (the prior). `u0` must be greater than 0.
- `lower`, `upper`: the tolerance limits.
- `a_lower`, `a_upper`: the acceptance limits, `a_lower` not above `a_upper`.
- `u_m`: the standard uncertainty of the measurement. It must be greater than 0.

Real arguments are `real(c_double)` or `real(c_float)`; the kind picks the function. A limit that is NaN is absent. A list is passed with its length (`_len`, `integer(c_size_t)`).

**Result:** The probability, from 0 to 1.

**It fails when:** An input is not valid, or `u_m` is so small against `u0` that more than two million panels are needed. The status is not 0; `detail` names the input.

### producer_risk

**In plain words:** Gives the chance that an item is in tolerance and still rejected.

```fortran
status = gum_producer_risk(y0, u0, lower, upper, a_lower, a_upper, u_m, out, detail)
```

**Inputs:**
- `y0`, `u0`: the mean and standard deviation of the true values of the items (the prior). `u0` must be greater than 0.
- `lower`, `upper`: the tolerance limits.
- `a_lower`, `a_upper`: the acceptance limits, `a_lower` not above `a_upper`.
- `u_m`: the standard uncertainty of the measurement. It must be greater than 0.

Real arguments are `real(c_double)` or `real(c_float)`; the kind picks the function. A limit that is NaN is absent. A list is passed with its length (`_len`, `integer(c_size_t)`).

**Result:** The probability, from 0 to 1.

**It fails when:** The same as for `consumer_risk`: An input is not valid, or `u_m` is so small against `u0` that more than two million panels are needed. The status is not 0; `detail` names the input.

### en_number

**In plain words:** Tells you how far a laboratory result is from a reference, in units of their combined expanded uncertainty.

```fortran
status = gum_en_number(x, expanded_u_x, x_ref, expanded_u_ref, out, detail)
```

**Inputs:**
- `x`, `x_ref`: the result and the reference, in one unit. Finite.
- `expanded_u_x`, `expanded_u_ref`: their expanded uncertainties, in the same unit. Each must be finite and not negative.

Real arguments are `real(c_double)` or `real(c_float)`; the kind picks the function.

**Result:** The En number, with no unit.

**It fails when:** an input is not finite, an uncertainty is negative, or both uncertainties are 0. The status is not 0; `detail` names the input.

### zeta_score

**In plain words:** Tells you how far a result is from a reference, in units of their combined standard uncertainty.

```fortran
status = gum_zeta_score(x, u_x, x_ref, u_ref, out, detail)
```

**Inputs:**
- `x`, `x_ref`: the result and the reference, in one unit.
- `u_x`, `u_ref`: their standard uncertainties, in the same unit. Each must be finite and not negative.

Real arguments are `real(c_double)` or `real(c_float)`; the kind picks the function.

**Result:** The zeta score, with no unit.

**It fails when:** an input is not finite, an uncertainty is negative, or both are 0. The status is not 0; `detail` names the input.

### z_score

**In plain words:** Tells you how far a result is from the assigned value, in units of the standard deviation for proficiency assessment.

```fortran
status = gum_z_score(x, assigned, sigma_pt, out, detail)
```

**Inputs:**
- `x`, `assigned`: the result and the assigned value, in one unit.
- `sigma_pt`: the standard deviation for proficiency assessment, in the same unit. It must be greater than 0.

Real arguments are `real(c_double)` or `real(c_float)`; the kind picks the function.

**Result:** The z score, with no unit.

**It fails when:** an input is not finite or `sigma_pt` is not greater than 0. The status is not 0; `detail` names the input.

### z_prime_score

**In plain words:** Tells you how far a result is from the assigned value, when the assigned value has its own uncertainty.

```fortran
status = gum_z_prime_score(x, assigned, sigma_pt, u_assigned, out, detail)
```

**Inputs:**
- `x`, `assigned`: the result and the assigned value, in one unit.
- `sigma_pt`: greater than 0, in the same unit.
- `u_assigned`: the standard uncertainty of the assigned value. Each must be finite and not negative.

Real arguments are `real(c_double)` or `real(c_float)`; the kind picks the function.

**Result:** The z' score, with no unit.

**It fails when:** an input is not finite, `sigma_pt` is not greater than 0, or `u_assigned` is negative. The status is not 0; `detail` names the input.

### score_class

**In plain words:** It was meant to tell you if a score is satisfactory, questionable or unsatisfactory. Compare the score with your own limits.

```fortran
status = gum_score_class(score, kind, out, detail)
```

**Inputs:**
- `score`: the score, with no unit.
- `kind`: the integer code 0 (En), 1 (zeta), 2 (z) or 3 (z prime).

Real arguments are `real(c_double)` or `real(c_float)`; the kind picks the function.

**Result:** `out` is 0 for satisfactory, 1 for questionable or 2 for unsatisfactory.

**It fails when:** the score is not finite. The status is not 0; `detail` names the input.

### degree_of_equivalence

**In plain words:** Tells you the difference between a result and a reference, with its uncertainty.

```fortran
status = gum_degree_of_equivalence(x, u_x, x_ref, u_ref, covariance, out, detail)
```

**Inputs:**
- `x`, `x_ref`: in one unit.
- `u_x`, `u_ref`: standard uncertainties. Each must be finite and not negative.
- `covariance`: in the square of that unit. Finite.

Real arguments are `real(c_double)` or `real(c_float)`; the kind picks the function.

**Result:** The difference, its standard uncertainty and its expanded uncertainty (k = 2). `out` holds 3 values in this order: `d`, `u_d`, `expanded`.

**It fails when:** an input is not finite, an uncertainty is negative, or the variance of the difference is negative. The status is not 0; `detail` names the input.

### pairwise_degree_of_equivalence

**In plain words:** Tells you the difference between two independent results, with its uncertainty.

```fortran
status = gum_pairwise_degree_of_equivalence(x_i, u_i, x_j, u_j, out, detail)
```

**Inputs:**
- `x_i`, `x_j`: in one unit.
- `u_i`, `u_j`: standard uncertainties. Each must be finite and not negative.

Real arguments are `real(c_double)` or `real(c_float)`; the kind picks the function.

**Result:** The difference, its standard uncertainty and its expanded uncertainty (k = 2). `out` holds 3 values in this order: `d`, `u_d`, `expanded`.

**It fails when:** an input is not finite or an uncertainty is negative. The status is not 0; `detail` names the input.

### degree_of_equivalence_to_weighted_mean

**In plain words:** Tells you how far result number `i` is from the weighted mean of all results.

```fortran
status = gum_degree_of_equivalence_to_weighted_mean(values, values_len, uncertainties, uncertainties_len, i, out, detail)
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.
- `i`: the zero-based index of the result.

Real arguments are `real(c_double)` or `real(c_float)`; the kind picks the function.

**Result:** The difference, its standard uncertainty and its expanded uncertainty (k = 2). `out` holds 3 values in this order: `d`, `u_d`, `expanded`.

**It fails when:** a list is too short or has the wrong length, a value is not valid, or `i` is out of range. The status is not 0; `detail` names the input.

### consistency_chi_square

**In plain words:** Tells you if several results agree within their uncertainties.

```fortran
status = gum_consistency_chi_square(values, values_len, uncertainties, uncertainties_len, out, detail)
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.

Real arguments are `real(c_double)` or `real(c_float)`; the kind picks the function.

**Result:** The chi-square value, the degrees of freedom (n - 1) and the upper tail probability. `out` holds 3 values in this order: `chi_square`, `dof`, `p`.

**It fails when:** a list is too short or has the wrong length, or a value is not valid. The status is not 0; `detail` names the input.

### consensus_dersimonian_laird

**In plain words:** Gives a consensus value of several results that disagree, with a dark uncertainty that covers the disagreement.

```fortran
status = gum_consensus_dersimonian_laird(values, values_len, uncertainties, uncertainties_len, out, detail)
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.

Real arguments are `real(c_double)` or `real(c_float)`; the kind picks the function.

**Result:** The mean, its standard uncertainty and the dark variance `tau2` (the square of the unit). `out` holds 3 values in this order: `mean`, `u_mean`, `tau2`.

**It fails when:** a list is too short or has the wrong length, or a value is not valid. The status is not 0; `detail` names the input.

### consensus_mandel_paule

**In plain words:** Gives a consensus value of several results that disagree, with a dark uncertainty found by the Mandel-Paule method.

```fortran
status = gum_consensus_mandel_paule(values, values_len, uncertainties, uncertainties_len, out, detail)
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.

Real arguments are `real(c_double)` or `real(c_float)`; the kind picks the function.

**Result:** The mean, its standard uncertainty and the dark variance `tau2` (the square of the unit). `out` holds 3 values in this order: `mean`, `u_mean`, `tau2`.

**It fails when:** a list is too short or has the wrong length, a value is not valid, or no bracket of the root is found. The status is not 0; `detail` names the input.

## Release notes

- **Unreleased, in the repository:** first Fortran module, with double and single precision. Build it from a checkout, as Install shows.

## Source

The source folder is [fortran](https://github.com/ricemath/ricemath-gum/tree/main/fortran). Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-gum/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Conformity and comparison

The generic names `gum_conformity_probability`, `gum_conformity_decision`, `gum_en_number`, `gum_degree_of_equivalence`,
`gum_consensus_mandel_paule` and the others follow the C names. The kind of the real arguments picks the 64-bit or 32-bit function.
An absent limit is NaN. Rules and score kinds are integer codes. A function with two or three results writes them to an array `out`.
Example: `status = gum_en_number(1.0_dp, 2.0_dp, 0.0_dp, 2.0_dp, y, detail)` gives `y` = 0.35355339.

Example for the groups of limits, capability, scores and consensus (the values come from the examples of the function list):

```fortran
program conformity_example
  use, intrinsic :: iso_c_binding
  use ricemath_gum
  implicit none
  real(c_double) :: w, lim(2), cap, tur, z, cons(3)
  integer(c_int32_t) :: cls, status
  type(rm_gum_error_detail) :: detail

  status = gum_guard_band_simple(0.5_c_double, 1.0_c_double, w, detail)
  status = gum_acceptance_limits_guarded(-2.0_c_double, 2.0_c_double, 0.5_c_double, lim, detail)
  print '(a,f4.1,2f5.1)', 'w, limits: ', w, lim
  status = gum_measurement_capability_index(-2.0_c_double, 2.0_c_double, 0.5_c_double, cap, detail)
  status = gum_test_uncertainty_ratio(-2.0_c_double, 2.0_c_double, 0.5_c_double, tur, detail)
  print '(a,f3.1,f4.1)', 'capability, ratio: ', cap, tur
  status = gum_z_score(12.0_c_double, 10.0_c_double, 0.5_c_double, z, detail)
  status = gum_score_class(2.5_c_double, 1_c_int32_t, cls, detail)
  print '(a,f3.1,i2)', 'z, class: ', z, cls
  status = gum_consensus_dersimonian_laird([10.0_c_double, 12.0_c_double, 11.0_c_double], 3_c_size_t, &
    [0.5_c_double, 0.5_c_double, 0.5_c_double], 3_c_size_t, cons, detail)
  print '(a,f7.4,f7.4,f7.4)', 'mean, u, tau2:', cons
end program conformity_example
```

Output:

```text
w, limits:  0.5 -1.5  1.5
capability, ratio: 2.0 4.0
z, class: 4.0 1
mean, u, tau2:11.0000 0.5774 0.7500
```
