# gum, for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-gum/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-gum/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-gum/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-gum/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-gum/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#vb)

## In plain words

Every measurement is a little wrong. This library tells you how wrong a result can be.
You give it the size of the small errors in each measured value and the rule that turns them into a result.
It gives back how far the result can be from the true value.

## Install

You need R, a C compiler and Rust (cargo).

```sh
git clone https://github.com/ricemath/ricemath-gum
cd ricemath-gum
cargo build --release -p ricemath-gum-capi
RICEMATH_GUM_ROOT="$PWD" R CMD INSTALL r
```

## Example

```r
library(ricemathgum)

# The area of a box, 2 m by 3 m. Each side has a standard uncertainty of 0.1 m.
b <- uncertainty_budget(function(x) x[[1]] * x[[2]], x = c(2, 3), u = c(0.1, 0.1))
cat("area:", b$y, "square metres\n")
cat("standard uncertainty:", format(b$combined_standard_uncertainty, digits = 4), "\n")
cat("95 % range: plus or minus", format(b$expanded_uncertainty, digits = 4), "\n")
```

Output:

```text
area: 6 square metres
standard uncertainty: 0.3606 
95 % range: plus or minus 0.7067 
```

## Read an error

A wrong input stops the call with an error of class `gum_error`. R keeps running.

```r
e <- tryCatch(normal_quantile(2), gum_error = function(e) e)
e$kind      # "invalid_input"
e$argument  # "p"
e$reason    # "must be finite and strictly between 0 and 1"
```

The kind is `invalid_input` (correct the named input), `no_value` (there is no answer for
these inputs) or `no_convergence` (the calculation did not settle).

## How to call

- Every function takes `single = FALSE`. With `single = TRUE` it calculates with 32-bit numbers.
- Indexes count from 1.
- A matrix can be an R matrix. A flat list is read row by row.
- Describe an input with `normal(mean, standard_deviation)`, `rectangular(lower, upper)`,
  `triangular(lower, mode, upper)`, `arcsine(lower, upper)` or
  `student_t(mean, scale, degrees_of_freedom)`.
- Random functions use the random numbers of R (see `set.seed`). Give `seed` to repeat a run
  with the same numbers in every language of this library.
- `version()`, `error_kind(code)` and `error_kind_name(code)` tell the version and name a status code.
- The function `sample` of the library is `gum_sample` in R, because R has its own `sample`.

## Functions

### combined_standard_uncertainty

**In plain words:** Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. Use it when the inputs are not linked to each other.

```r
combined_standard_uncertainty(c, u, single = FALSE)
```

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite. The list must have at least one value.
- `u`: the standard uncertainties of the inputs, in the unit of each input. Each must be finite and not negative. The list must be as long as `c`.

**Result:** The combined standard uncertainty, in the unit of the result.

### combined_standard_uncertainty_correlated

**In plain words:** Tells you how uncertain a result is when some inputs are linked to each other. You give the strength of each link as a correlation number.

```r
combined_standard_uncertainty_correlated(c, u, r, single = FALSE)
```

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative.
- `r`: the correlation matrix, with no unit, as a flat list row by row. It must hold n times n values. Each value is from -1 to 1, the matrix is symmetric, and the diagonal is 1.

**Result:** The combined standard uncertainty, in the unit of the result.

### combined_standard_uncertainty_covariance

**In plain words:** Tells you how uncertain a result is when you know the covariance table of the inputs. Use it when you have covariances and not correlations.

```r
combined_standard_uncertainty_covariance(c, v, single = FALSE)
```

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `v`: the covariance matrix as a flat list row by row, in the product of the units of the two inputs. It must hold n times n values. It is symmetric, and the diagonal values are not negative.

**Result:** The combined standard uncertainty, in the unit of the result.

### sensitivity_coefficients

**In plain words:** Tells you how much the result changes when you change one input a little. It does this for every input, and it also gives you the result itself. You write the model one time and the library does the rest.

```r
sensitivity_coefficients(model, x, single = FALSE)
```

**Inputs:**
- `model`: your model, an R function of one list `x`. Write it with `+ - * / ^`, `exp`, `log`, `sqrt`, `sin` and `cos`.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.

**Result:** The value of the model at `x`, in the unit of the result.

### mixed_derivatives

**In plain words:** Tells you how the result changes when you change two inputs together. You need it when the first-order sensitivities are not enough.

```r
mixed_derivatives(model, x, i, j, single = FALSE)
```

**Inputs:**
- `model`: your model, an R function of one list `x`. Write it with `+ - * / ^`, `exp`, `log`, `sqrt`, `sin` and `cos`.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `i`: the index of the first input, from 1 to the length of `x`.
- `j`: the index of the second input, from 1 to the length of `x`.

**Result:** The value of the model and its derivatives up to order three along the two chosen inputs.

### second_order_standard_uncertainty

**In plain words:** Tells you how uncertain a result is when the model bends a lot. The simple method can be too small then. Use this one when the inputs are independent and follow the normal distribution.

```r
second_order_standard_uncertainty(model, x, u, single = FALSE)
```

**Inputs:**
- `model`: your model, an R function of one list `x`. Write it with `+ - * / ^`, `exp`, `log`, `sqrt`, `sin` and `cos`.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative. The list must be as long as `x`.

**Result:** The combined standard uncertainty with second-order terms, in the unit of the result.

### effective_degrees_of_freedom

**In plain words:** Tells you how much data supports the final uncertainty. You need it to choose the right coverage factor when some inputs come from few measurements.

```r
effective_degrees_of_freedom(c, u, nu, single = FALSE)
```

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative.
- `nu`: the degrees of freedom of each input, with no unit. Each must be greater than 0. Infinity is allowed.

**Result:** The effective degrees of freedom, with no unit. It can be infinity.

### type_b_degrees_of_freedom

**In plain words:** Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. You say how sure you are of that uncertainty.

```r
type_b_degrees_of_freedom(relative_uncertainty, single = FALSE)
```

**Inputs:**
- `relative_uncertainty`: how uncertain the uncertainty itself is, as a fraction with no unit. It must be finite and not negative. A value of 0.25 means 25 percent.

**Result:** The degrees of freedom, with no unit. A value of 0 gives infinity.

### normal_cdf

**In plain words:** Tells you how likely it is that a normal value is at or below a given number. The number is counted in standard deviations from the mean.

```r
normal_cdf(z, single = FALSE)
```

**Inputs:**
- `z`: the value, in standard deviations, with no unit. It can be any number, and it can be infinity. It cannot be NaN.

**Result:** The cumulative probability, from 0 to 1.

### normal_quantile

**In plain words:** Tells you which value has a given share of the normal values below it. It is the opposite of `normal_cdf`.

```r
normal_quantile(p, single = FALSE)
```

**Inputs:**
- `p`: the cumulative probability, with no unit. It must be finite and strictly between 0 and 1.

**Result:** The value, in standard deviations, with no unit.

### student_t_cdf

**In plain words:** Tells you how likely it is that a Student t value is at or below a given number. Use it when you have little data.

```r
student_t_cdf(t, nu, single = FALSE)
```

**Inputs:**
- `t`: the value, with no unit. It must not be NaN.
- `nu`: the degrees of freedom, with no unit. It must be finite and greater than 0. It can be a fraction.

**Result:** The cumulative probability, from 0 to 1.

### student_t_quantile

**In plain words:** Tells you which Student t value has a given share of the values below it. It is the opposite of `student_t_cdf`.

```r
student_t_quantile(p, nu, single = FALSE)
```

**Inputs:**
- `p`: the cumulative probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be finite and greater than 0.

**Result:** The t value, with no unit.

### coverage_factor

**In plain words:** Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. Use 0.95 for the usual range of 95 in 100.

```r
coverage_factor(p, nu, single = FALSE)
```

**Inputs:**
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity selects the normal distribution.

**Result:** The coverage factor k, with no unit.

### expanded_uncertainty

**In plain words:** Tells you the wide range around your result that holds the true value with the chance you want. It is the number that you report with a result.

```r
expanded_uncertainty(u_c, p, nu, single = FALSE)
```

**Inputs:**
- `u_c`: the combined standard uncertainty, in the unit of the result. It must be finite and not negative.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity is allowed.

**Result:** The expanded uncertainty, in the unit of the result.

### coverage_probability

**In plain words:** Tells you how likely it is that the true value is inside a range of a given width. It is the opposite of `coverage_factor`.

```r
coverage_probability(k, nu, single = FALSE)
```

**Inputs:**
- `k`: the coverage factor, with no unit. It must not be negative. Infinity is allowed.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity is allowed.

**Result:** The coverage probability, from 0 to 1. A `k` of infinity gives 1.

### uncertainty_budget

**In plain words:** Does the whole job in one call. It finds the result, its uncertainty and the range to report. Use it when you want one answer and not each step.

```r
uncertainty_budget(model, x, u, nu = rep(Inf, length(x)), r = NULL, p = 0.95, single = FALSE)
```

**Inputs:**
- `model`: your model, an R function of one list `x`. Write it with `+ - * / ^`, `exp`, `log`, `sqrt`, `sin` and `cos`.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative.
- `nu`: the degrees of freedom of each input, with no unit. Each must be greater than 0. Infinity is allowed.
- `r`: the correlation matrix, or none. If you give it, every `nu` must be infinity.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.

**Result:** A budget with the result `y`, the combined standard uncertainty, the effective degrees of freedom, the coverage factor and the expanded uncertainty.

### uniform_open

**In plain words:** Turns random bits into a random number between 0 and 1. The number is never exactly 0 and never exactly 1.

```r
uniform_open(bits, single = FALSE)
```

**Inputs:**
- `bits`: 64 random bits as an unsigned integer. Any value is allowed.

**Result:** A number strictly between 0 and 1, with no unit.

### sample

**In plain words:** Draws one random value from a distribution that you describe. Use it to try one possible value of an input.

```r
gum_sample(distribution, n = 1, seed = NULL, single = FALSE)
```

**Inputs:**
- `distribution`: one of normal (mean and standard deviation), rectangular (lower and upper), triangular (lower, mode and upper), arcsine (lower and upper) or Student t (mean, scale and degrees of freedom). The numbers are in the unit of the quantity.

**Result:** One random value, in the unit of the quantity.

### mc_summary

**In plain words:** Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. Use it when you ran the trials yourself.

```r
mc_summary(values, p = 0.95, single = FALSE)
```

**Inputs:**
- `values`: the model values of all trials, in the unit of the result. Each must be finite. The function sorts the list in place. You need enough values for the chosen `p`.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.

**Result:** The mean, the standard uncertainty, and the ends of the symmetric range and of the shortest range.

### monte_carlo_fixed

**In plain words:** Finds the uncertainty of a result by trying a fixed number of random inputs. Use it when the simple method does not fit your model.

```r
monte_carlo_fixed(model, inputs, p = 0.95, trials = 100000, seed = NULL, single = FALSE)
```

**Inputs:**
- `model`: your model, an R function of one numeric vector `x`. It returns one number.
- `inputs`: one distribution for each input. The list must have at least one value. The inputs are independent.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.

**Result:** A summary with the mean, the standard uncertainty and the ranges, in the unit of the result.

### monte_carlo_adaptive

**In plain words:** Finds the uncertainty by trying batches of random inputs until the answer is stable. Use it when you do not know how many trials you need.

```r
monte_carlo_adaptive(model, inputs, p = 0.95, significant_digits = 2, max_trials = 1000000, seed = NULL, single = FALSE)
```

**Inputs:**
- `model`: your model, an R function of one numeric vector `x`. It returns one number.
- `inputs`: one distribution for each input. The list must have at least one value.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `significant_digits`: how many digits must be stable, from 1 to 15.

**Result:** The summary, the number of trials, the number of batches and the numerical tolerance.

### conformity_probability

**In plain words:** Tells you how likely it is that the true value is inside a tolerance, given a measured value and its standard uncertainty.

```r
conformity_probability(y, u, nu, lower = NA, upper = NA, single = FALSE)
```

**Inputs:**
- `y`: the measured value.
- `u`: the standard uncertainty, in the unit of `y`. It must be finite and greater than 0.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Use infinity for the normal distribution.
- `lower`, `upper`: the tolerance limits, in the unit of `y`. `lower` must be below `upper`. A limit of minus or plus infinity is one-sided.

Numbers are `numeric`. An absent limit is `NA` or `NULL`. `single = TRUE` gives the 32-bit form.

**Result:** The probability, from 0 to 1.

**It fails when:** `y` or `u` is not finite, `u` is 0 or negative, `nu` is NaN or not above 0, or `lower` is NaN or not below `upper`. R raises an error of class `gum_error`.

### nonconformance_probability

**In plain words:** Tells you how likely it is that the true value is outside a tolerance.

```r
nonconformance_probability(y, u, nu, lower = NA, upper = NA, single = FALSE)
```

**Inputs:**
- `y`: the measured value.
- `u`: the standard uncertainty, in the unit of `y`. It must be finite and greater than 0.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Use infinity for the normal distribution.
- `lower`, `upper`: the tolerance limits, in the unit of `y`. `lower` must be below `upper`. A limit of minus or plus infinity is one-sided.

Numbers are `numeric`. An absent limit is `NA` or `NULL`. `single = TRUE` gives the 32-bit form.

**Result:** The probability, from 0 to 1.

**It fails when:** The same as for `conformity_probability`: `y` or `u` is not finite, `u` is 0 or negative, `nu` is NaN or not above 0, or `lower` is NaN or not below `upper`. R raises an error of class `gum_error`.

### acceptance_limits

**In plain words:** Gives the range of measured values for which the conformity probability is at least a chosen value.

```r
acceptance_limits(lower, upper, u, min_probability, single = FALSE)
```

**Inputs:**
- `lower`, `upper`: the tolerance limits. A limit of minus or plus infinity is one-sided.
- `u`: the standard uncertainty, in the unit of the limits. It must be finite and greater than 0.
- `min_probability`: with no unit, strictly between 0 and 1.

Numbers are `numeric`. An absent limit is `NA` or `NULL`. `single = TRUE` gives the 32-bit form.

**Result:** The two acceptance limits, `(A_L, A_U)`. It is a numeric vector with the names `lower`, `upper`.

**It fails when:** `lower` is NaN or not below `upper`, `u` is not valid, `min_probability` is outside 0 to 1, or no measured value reaches the probability. R raises an error of class `gum_error`.

### guard_band_simple

**In plain words:** Gives the width of a guard band as a multiple of the expanded uncertainty.

```r
guard_band_simple(expanded_uncertainty, multiplier, single = FALSE)
```

**Inputs:**
- `expanded_uncertainty`: finite and at least 0, in the unit of the measurand.
- `multiplier`: finite, with no unit. A negative value relaxes the acceptance.

Numbers are `numeric`.

**Result:** The width `w = multiplier * expanded_uncertainty`.

**It fails when:** `expanded_uncertainty` is negative or not finite, or `multiplier` is not finite. R raises an error of class `gum_error`.

### acceptance_limits_guarded

**In plain words:** Moves each tolerance limit inward by a guard band width.

```r
acceptance_limits_guarded(lower, upper, w, single = FALSE)
```

**Inputs:**
- `lower`, `upper`: the tolerance limits.
- `w`: the guard band width, finite, in the unit of the limits. Negative widens the interval.

Numbers are `numeric`. An absent limit is `NA` or `NULL`. `single = TRUE` gives the 32-bit form.

**Result:** The pair `(lower + w, upper - w)`. It is a numeric vector with the names `lower`, `upper`.

**It fails when:** `lower` is NaN or not below `upper`, `w` is not finite, or `w` is so large that no interval is left. R raises an error of class `gum_error`.

### conformity_decision

**In plain words:** Says accept or reject for a measured value by a chosen rule, and gives the conformity probability.

```r
conformity_decision(y, u, lower = NA, upper = NA, rule = "simple", parameter = 0, single = FALSE)
```

**Inputs:**
- `y`, `u`, `lower`, `upper`: as in `conformity_probability`, with the normal distribution.
- `rule`: `"simple"`, `"guard_band"` or `"min_probability"`.
- `parameter`: the width `w` for `"guard_band"`, or the probability `p` for `"min_probability"`. The simple rule does not use it.

Numbers are `numeric`. An absent limit is `NA` or `NULL`. `single = TRUE` gives the 32-bit form.

**Result:** A list with `decision` (`"accept"` or `"reject"`) and `probability`.

**It fails when:** An input of `conformity_probability` is not valid, `w` is not finite, or `p` is outside 0 to 1. R raises an error of class `gum_error`.

### measurement_capability_index

**In plain words:** Gives the tolerance width divided by four standard uncertainties.

```r
measurement_capability_index(lower, upper, u, single = FALSE)
```

**Inputs:**
- `lower`, `upper`: finite tolerance limits, `lower` below `upper`.
- `u`: the standard uncertainty. It must be finite and greater than 0.

Numbers are `numeric`. An absent limit is `NA` or `NULL`. `single = TRUE` gives the 32-bit form.

**Result:** `(upper - lower) / (4 u)`, with no unit.

**It fails when:** A limit is not finite, `lower` is not below `upper`, or `u` is not valid. R raises an error of class `gum_error`.

### test_uncertainty_ratio

**In plain words:** Gives the tolerance width divided by two expanded uncertainties.

```r
test_uncertainty_ratio(lower, upper, expanded_uncertainty, single = FALSE)
```

**Inputs:**
- `lower`, `upper`: finite tolerance limits, `lower` below `upper`.
- `expanded_uncertainty`: finite and greater than 0.

Numbers are `numeric`. An absent limit is `NA` or `NULL`. `single = TRUE` gives the 32-bit form.

**Result:** `(upper - lower) / (2 U)`, with no unit.

**It fails when:** A limit is not finite, `lower` is not below `upper`, or `expanded_uncertainty` is not valid. R raises an error of class `gum_error`.

### consumer_risk

**In plain words:** Gives the chance that an item is out of tolerance and still accepted.

```r
consumer_risk(y0, u0, lower = NA, upper = NA, a_lower = NA, a_upper = NA, u_m, single = FALSE)
```

**Inputs:**
- `y0`, `u0`: the mean and standard deviation of the true values of the items (the prior). `u0` must be greater than 0.
- `lower`, `upper`: the tolerance limits.
- `a_lower`, `a_upper`: the acceptance limits, `a_lower` not above `a_upper`.
- `u_m`: the standard uncertainty of the measurement. It must be greater than 0.

Numbers are `numeric`. An absent limit is `NA` or `NULL`. `single = TRUE` gives the 32-bit form.

**Result:** The probability, from 0 to 1.

**It fails when:** An input is not valid, or `u_m` is so small against `u0` that more than two million panels are needed. R raises an error of class `gum_error`.

### producer_risk

**In plain words:** Gives the chance that an item is in tolerance and still rejected.

```r
producer_risk(y0, u0, lower = NA, upper = NA, a_lower = NA, a_upper = NA, u_m, single = FALSE)
```

**Inputs:**
- `y0`, `u0`: the mean and standard deviation of the true values of the items (the prior). `u0` must be greater than 0.
- `lower`, `upper`: the tolerance limits.
- `a_lower`, `a_upper`: the acceptance limits, `a_lower` not above `a_upper`.
- `u_m`: the standard uncertainty of the measurement. It must be greater than 0.

Numbers are `numeric`. An absent limit is `NA` or `NULL`. `single = TRUE` gives the 32-bit form.

**Result:** The probability, from 0 to 1.

**It fails when:** The same as for `consumer_risk`: An input is not valid, or `u_m` is so small against `u0` that more than two million panels are needed. R raises an error of class `gum_error`.

### en_number

**In plain words:** Tells you how far a laboratory result is from a reference, in units of their combined expanded uncertainty.

```r
en_number(x, expanded_u_x, x_ref, expanded_u_ref, single = FALSE)
```

**Inputs:**
- `x`, `x_ref`: the result and the reference, in one unit. Finite.
- `expanded_u_x`, `expanded_u_ref`: their expanded uncertainties, in the same unit. Each must be finite and not negative.

Numbers are `numeric`.

**Result:** The En number, with no unit.

**It fails when:** an input is not finite, an uncertainty is negative, or both uncertainties are 0. R raises an error of class `gum_error`.

### zeta_score

**In plain words:** Tells you how far a result is from a reference, in units of their combined standard uncertainty.

```r
zeta_score(x, u_x, x_ref, u_ref, single = FALSE)
```

**Inputs:**
- `x`, `x_ref`: the result and the reference, in one unit.
- `u_x`, `u_ref`: their standard uncertainties, in the same unit. Each must be finite and not negative.

Numbers are `numeric`.

**Result:** The zeta score, with no unit.

**It fails when:** an input is not finite, an uncertainty is negative, or both are 0. R raises an error of class `gum_error`.

### z_score

**In plain words:** Tells you how far a result is from the assigned value, in units of the standard deviation for proficiency assessment.

```r
z_score(x, assigned, sigma_pt, single = FALSE)
```

**Inputs:**
- `x`, `assigned`: the result and the assigned value, in one unit.
- `sigma_pt`: the standard deviation for proficiency assessment, in the same unit. It must be greater than 0.

Numbers are `numeric`.

**Result:** The z score, with no unit.

**It fails when:** an input is not finite or `sigma_pt` is not greater than 0. R raises an error of class `gum_error`.

### z_prime_score

**In plain words:** Tells you how far a result is from the assigned value, when the assigned value has its own uncertainty.

```r
z_prime_score(x, assigned, sigma_pt, u_assigned, single = FALSE)
```

**Inputs:**
- `x`, `assigned`: the result and the assigned value, in one unit.
- `sigma_pt`: greater than 0, in the same unit.
- `u_assigned`: the standard uncertainty of the assigned value. Each must be finite and not negative.

Numbers are `numeric`.

**Result:** The z' score, with no unit.

**It fails when:** an input is not finite, `sigma_pt` is not greater than 0, or `u_assigned` is negative. R raises an error of class `gum_error`.

### score_class

**In plain words:** It was meant to tell you if a score is satisfactory, questionable or unsatisfactory. Compare the score with your own limits.

```r
score_class(score, kind, single = FALSE)
```

**Inputs:**
- `score`: the score, with no unit.
- `kind`: `"En"`, `"Zeta"`, `"Z"` or `"ZPrime"`.

Numbers are `numeric`.

**Result:** `"satisfactory"`, `"questionable"` or `"unsatisfactory"`.

**It fails when:** the score is not finite. R raises an error of class `gum_error`.

### degree_of_equivalence

**In plain words:** Tells you the difference between a result and a reference, with its uncertainty.

```r
degree_of_equivalence(x, u_x, x_ref, u_ref, covariance = 0, single = FALSE)
```

**Inputs:**
- `x`, `x_ref`: in one unit.
- `u_x`, `u_ref`: standard uncertainties. Each must be finite and not negative.
- `covariance`: in the square of that unit. Finite.

Numbers are `numeric`.

**Result:** The difference, its standard uncertainty and its expanded uncertainty (k = 2). It is a numeric vector with the names `d`, `u_d`, `expanded`.

**It fails when:** an input is not finite, an uncertainty is negative, or the variance of the difference is negative. R raises an error of class `gum_error`.

### pairwise_degree_of_equivalence

**In plain words:** Tells you the difference between two independent results, with its uncertainty.

```r
pairwise_degree_of_equivalence(x_i, u_i, x_j, u_j, single = FALSE)
```

**Inputs:**
- `x_i`, `x_j`: in one unit.
- `u_i`, `u_j`: standard uncertainties. Each must be finite and not negative.

Numbers are `numeric`.

**Result:** The difference, its standard uncertainty and its expanded uncertainty (k = 2). It is a numeric vector with the names `d`, `u_d`, `expanded`.

**It fails when:** an input is not finite or an uncertainty is negative. R raises an error of class `gum_error`.

### degree_of_equivalence_to_weighted_mean

**In plain words:** Tells you how far result number `i` is from the weighted mean of all results.

```r
degree_of_equivalence_to_weighted_mean(values, uncertainties, i, single = FALSE)
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.
- `i`: the zero-based index of the result.

Numbers are `numeric`.

**Result:** The difference, its standard uncertainty and its expanded uncertainty (k = 2). It is a numeric vector with the names `d`, `u_d`, `expanded`.

**It fails when:** a list is too short or has the wrong length, a value is not valid, or `i` is out of range. R raises an error of class `gum_error`.

### consistency_chi_square

**In plain words:** Tells you if several results agree within their uncertainties.

```r
consistency_chi_square(values, uncertainties, single = FALSE)
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.

Numbers are `numeric`.

**Result:** The chi-square value, the degrees of freedom (n - 1) and the upper tail probability. It is a numeric vector with the names `chi_square`, `dof`, `p`.

**It fails when:** a list is too short or has the wrong length, or a value is not valid. R raises an error of class `gum_error`.

### consensus_dersimonian_laird

**In plain words:** Gives a consensus value of several results that disagree, with a dark uncertainty that covers the disagreement.

```r
consensus_dersimonian_laird(values, uncertainties, single = FALSE)
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.

Numbers are `numeric`.

**Result:** The mean, its standard uncertainty and the dark variance `tau2` (the square of the unit). It is a numeric vector with the names `mean`, `u_mean`, `tau2`.

**It fails when:** a list is too short or has the wrong length, or a value is not valid. R raises an error of class `gum_error`.

### consensus_mandel_paule

**In plain words:** Gives a consensus value of several results that disagree, with a dark uncertainty found by the Mandel-Paule method.

```r
consensus_mandel_paule(values, uncertainties, single = FALSE)
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.

Numbers are `numeric`.

**Result:** The mean, its standard uncertainty and the dark variance `tau2` (the square of the unit). It is a numeric vector with the names `mean`, `u_mean`, `tau2`.

**It fails when:** a list is too short or has the wrong length, a value is not valid, or no bracket of the root is found. R raises an error of class `gum_error`.

## More functions

Units: `p` is a probability between 0 and 1. A half width and the result have the unit of the measured value.

| Call | Result |
|---|---|
| `coverage_factor_trapezoidal(p, beta)` | Coverage factor of a trapezoidal distribution, no unit. `beta` is the top width divided by the base width. |
| `coverage_probability_trapezoidal(k, beta)` | Probability within `k` standard uncertainties, trapezoidal. |
| `coverage_factor_arcsine(p)` | Coverage factor of an arcsine distribution, no unit. |
| `coverage_region_factor(p, m)`, `coverage_region_probability(k, m)` | Factor and probability of a region for `m` results. |
| `type_b_rectangular(half_width)`, `type_b_triangular(half_width)`, `type_b_arcsine(half_width)` | Standard uncertainty from the limits of that shape. |
| `type_b_trapezoidal(half_width, beta)`, `type_b_curvilinear_trapezoidal(half_width, d)` | The same for a trapezoid. `d` says how uncertain the limits are. |
| `type_a_evaluation(values)` | Mean, standard deviation, standard uncertainty and degrees of freedom of repeated values. |
| `type_a_covariance_of_means(x, y)`, `type_a_correlation(x, y)` | Covariance of the two means (product of units) and correlation (no unit). |
| `relative_uncertainty_power_model(p, x, u)` | Relative uncertainty of a product of powers. `p` holds the powers. |
| `uncertainty_contributions(c, u)`, `contribution_shares(c, u)` | Part of each input in the result, in result units or as a share. |
| `output_covariance(c, v)`, `output_correlation(u_y)` | Covariance or correlation matrix of several results. |
| `gum_validation(y, u_expanded, low, high, u_mc)` | Says if the simple method agrees with a Monte Carlo range. |
| `mc_multivariate_summary(values)` | Estimate and covariance matrix of trials (one row for each trial). |
| `mc_coverage_region_factor(values, estimate, covariance, p)` | Factor of a region that holds the share `p` of the trials. |
| `monte_carlo_fixed_correlated(model, mean, v)` | Monte Carlo summary for linked normal inputs with covariance `v`. |

## Release notes

### 0.1.1

First version of the R package.

## Source

[The source folder](https://github.com/ricemath/ricemath-gum/tree/main/r)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Conformity and comparison

`conformity_probability()`, `conformity_decision()`, `en_number()`, `zeta_score()`, `degree_of_equivalence()`,
`consensus_dersimonian_laird()` and the other functions of the C library page take `single = TRUE` for the 32-bit form.
An absent limit is `NA` or `NULL`. The rule is a name (`"simple"`, `"guard_band"`, `"min_probability"`), the score kind is
`"En"`, `"Zeta"`, `"Z"` or `"ZPrime"`. Example: `en_number(1, 2, 0, 2)` is 0.35355339.
A rejected input raises an error of class `gum_error`.

Example for the groups of limits, capability, scores and consensus (the values come from the examples of the function list):

```r
library(ricemathgum)

guard_band_simple(0.5, 1)
acceptance_limits_guarded(-2, 2, 0.5)
measurement_capability_index(-2, 2, 0.5)
test_uncertainty_ratio(-2, 2, 0.5)
z_score(12, 10, 0.5)
score_class(2.5, "Zeta")
round(consensus_dersimonian_laird(c(10, 12, 11), c(0.5, 0.5, 0.5)), 4)
```

Output:

```text
[1] 0.5
lower upper 
 -1.5   1.5 
[1] 2
[1] 4
[1] 4
[1] "questionable"
   mean  u_mean    tau2 
11.0000  0.5774  0.7500 
```
