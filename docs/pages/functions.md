# ricemath-gum

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#vb)

## In plain words

Every measurement is a little wrong. A ruler, a scale or a sensor never gives the exact value.
This library tells you how wrong a result can be.
You give it the size of the small errors in each measured value and the rule that turns them into a result.
It gives back one number: how far the result can be from the true value.
For example, you measure a box that is 2 m long and 3 m wide, and each side is wrong by about 0.1 m.
The library tells you how wrong the area of 6 square metres can be.
Laboratories, engineers and scientists use it to report results that other people can trust.

## Words to know

- **Uncertainty:** a number that says how far a measured value can be from the true value.
- **Standard uncertainty:** the uncertainty of one value, written as one standard deviation.
- **Standard deviation:** a number that says how much repeated values spread around their mean.
- **Mean:** the sum of the values, divided by how many values you have.
- **Combined standard uncertainty:** the uncertainty of the final result, made from the uncertainty of each input.
- **Expanded uncertainty:** the combined standard uncertainty times a coverage factor. It gives a wider range.
- **Coverage probability:** how likely it is that the true value is inside the range. A value of 0.95 means 95 in 100.
- **Coverage factor:** the number that turns the combined standard uncertainty into the expanded uncertainty.
- **Sensitivity coefficient:** how much the result changes when one input changes by one unit.
- **Degrees of freedom:** a number that says how much data supports an uncertainty. More data gives a higher number.
- **Effective degrees of freedom:** one degrees-of-freedom number for the final result.
- **Type A:** an uncertainty that you find from repeated measurements.
- **Type B:** an uncertainty that you find from other facts, such as a certificate or the limits of a device.
- **Correlation:** a link between two inputs. They tend to be wrong in the same way, or in opposite ways.
- **Covariance:** a number that says how two inputs vary together. A table of covariances is a covariance matrix.
- **Normal distribution:** the bell-shaped spread of values that many measurements follow.
- **Student t distribution:** a bell-shaped spread with heavier tails. You use it when you have little data.
- **Quantile:** the value below which a given share of all values falls.
- **Cumulative probability:** the chance that a value is at or below a given number.
- **Dual number:** a number that carries its own rate of change. The library uses it to find exact sensitivity coefficients.
- **Jet:** like a dual number, but it carries more rates of change, up to order three.
- **Monte Carlo method:** a way to find an uncertainty by trying many random values and looking at the results.
- **Random source:** the thing that gives random numbers. You give it to the library, so you can repeat a run.
- **Model:** the rule that turns the input values into the result.
- **GUM:** the Guide to the Expression of Uncertainty in Measurement. It is the standard method that this library follows.

## Combine uncertainties

### combined_standard_uncertainty

**In plain words:** Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. Use it when the inputs are not linked to each other.

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite. The list must have at least one value.
- `u`: the standard uncertainties of the inputs, in the unit of each input. Each must be finite and not negative. The list must be as long as `c`.

**Result:** The combined standard uncertainty, in the unit of the result.

**It fails when:** an input is not finite (NaN or infinity), a standard uncertainty is negative, a list is empty, or the lists have different lengths.

**Method:** It adds the squares of each coefficient times its uncertainty and takes the square root.

### combined_standard_uncertainty_correlated

**In plain words:** Tells you how uncertain a result is when some inputs are linked to each other. You give the strength of each link as a correlation number.

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative.
- `r`: the correlation matrix, with no unit, as a flat list row by row. It must hold n times n values. Each value is from -1 to 1, the matrix is symmetric, and the diagonal is 1.

**Result:** The combined standard uncertainty, in the unit of the result.

**It fails when:** an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is not 1, a value is outside -1 to 1, or the matrix gives a negative variance.

**Method:** It adds the products of two coefficients, two uncertainties and their correlation for every pair of inputs, then takes the square root.

### combined_standard_uncertainty_covariance

**In plain words:** Tells you how uncertain a result is when you know the covariance table of the inputs. Use it when you have covariances and not correlations.

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `v`: the covariance matrix as a flat list row by row, in the product of the units of the two inputs. It must hold n times n values. It is symmetric, and the diagonal values are not negative.

**Result:** The combined standard uncertainty, in the unit of the result.

**It fails when:** an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is negative, or the matrix gives a negative variance.

**Method:** It adds the products of two coefficients and their covariance for every pair of inputs, then takes the square root.

## Find sensitivities

### sensitivity_coefficients

**In plain words:** Tells you how much the result changes when you change one input a little. It does this for every input, and it also gives you the result itself. You write the model one time and the library does the rest.

**Inputs:**
- `model`: your model, written with the `Model` trait.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `work`: a work list of dual numbers, as long as `x`.
- `c`: an output list, as long as `x`. The function writes the coefficients here.

**Result:** The value of the model at `x`, in the unit of the result. The function also fills `c`.

**It fails when:** an input is not finite, `x` is empty, a buffer has the wrong length, or the model gives a value that is not finite.

**Method:** It runs the model once for each input with dual numbers, which gives exact derivatives and needs no step size.

### mixed_derivatives

**In plain words:** Tells you how the result changes when you change two inputs together. You need it when the first-order sensitivities are not enough.

**Inputs:**
- `model`: your model, written with the `Model` trait.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `i`: the index of the first input, from 0 to the length of `x` minus 1.
- `j`: the index of the second input, from 0 to the length of `x` minus 1.
- `work`: a work list of jets, as long as `x`.

**Result:** The value of the model and its derivatives up to order three along the two chosen inputs.

**It fails when:** an input is not finite, `x` is empty, `i` or `j` is not less than the length of `x`, the work list has the wrong length, or the model gives a value that is not finite.

**Method:** It runs the model with jets, which carry the derivatives through each step of the calculation.

### second_order_standard_uncertainty

**In plain words:** Tells you how uncertain a result is when the model bends a lot. The simple method can be too small then. Use this one when the inputs are independent and follow the normal distribution.

**Inputs:**
- `model`: your model, written with the `Model` trait.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative. The list must be as long as `x`.
- `work`: a work list of jets, as long as `x`.

**Result:** The combined standard uncertainty with second-order terms, in the unit of the result.

**It fails when:** an input is not finite, a list is empty or has the wrong length, a standard uncertainty is negative, or the result is not a real number.

**Method:** It adds the second derivatives of the model to the first-order sum, using jets.

## Degrees of freedom

### effective_degrees_of_freedom

**In plain words:** Tells you how much data supports the final uncertainty. You need it to choose the right coverage factor when some inputs come from few measurements.

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative.
- `nu`: the degrees of freedom of each input, with no unit. Each must be greater than 0. Infinity is allowed.

**Result:** The effective degrees of freedom, with no unit. It can be infinity.

**It fails when:** an input is not finite (except infinity in `nu`), a standard uncertainty is negative, a degrees-of-freedom value is zero or negative, a list is empty or has the wrong length, or all contributions are zero.

**Method:** It uses the Welch-Satterthwaite formula, which divides the fourth power of the combined uncertainty by the sum of each contribution to the fourth power over its degrees of freedom.

### type_b_degrees_of_freedom

**In plain words:** Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. You say how sure you are of that uncertainty.

**Inputs:**
- `relative_uncertainty`: how uncertain the uncertainty itself is, as a fraction with no unit. It must be finite and not negative. A value of 0.25 means 25 percent.

**Result:** The degrees of freedom, with no unit. A value of 0 gives infinity.

**It fails when:** the input is not finite or is negative, or the result is too large to store.

**Method:** It divides 1 by two times the square of the relative uncertainty.

## Normal and Student t distributions

### normal_cdf

**In plain words:** Tells you how likely it is that a normal value is at or below a given number. The number is counted in standard deviations from the mean.

**Inputs:**
- `z`: the value, in standard deviations, with no unit. It can be any number, and it can be infinity. It cannot be NaN.

**Result:** The cumulative probability, from 0 to 1.

**It fails when:** `z` is NaN.

**Method:** It evaluates the normal distribution function with the error function.

### normal_quantile

**In plain words:** Tells you which value has a given share of the normal values below it. It is the opposite of `normal_cdf`.

**Inputs:**
- `p`: the cumulative probability, with no unit. It must be finite and strictly between 0 and 1.

**Result:** The value, in standard deviations, with no unit.

**It fails when:** `p` is not finite, or is 0 or 1 or outside that range.

**Method:** It inverts the normal distribution function with a rational approximation and a refinement step.

### student_t_cdf

**In plain words:** Tells you how likely it is that a Student t value is at or below a given number. Use it when you have little data.

**Inputs:**
- `t`: the value, with no unit. It must not be NaN.
- `nu`: the degrees of freedom, with no unit. It must be finite and greater than 0. It can be a fraction.

**Result:** The cumulative probability, from 0 to 1.

**It fails when:** `t` is NaN, `nu` is not finite, `nu` is zero or negative, or the calculation does not converge.

**Method:** It uses the regularized incomplete beta function.

### student_t_quantile

**In plain words:** Tells you which Student t value has a given share of the values below it. It is the opposite of `student_t_cdf`.

**Inputs:**
- `p`: the cumulative probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be finite and greater than 0.

**Result:** The t value, with no unit.

**It fails when:** `p` is outside 0 to 1, `nu` is not finite or is not positive, or the calculation does not converge.

**Method:** It searches for the value whose cumulative probability equals `p`.

## Coverage and budgets

### coverage_factor

**In plain words:** Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. Use 0.95 for the usual range of 95 in 100.

**Inputs:**
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity selects the normal distribution.

**Result:** The coverage factor k, with no unit.

**It fails when:** `p` is outside 0 to 1 or is not finite, `nu` is NaN or is not positive, or the calculation does not converge.

**Method:** It takes the quantile of the Student t distribution, or of the normal distribution for infinite `nu`, for a symmetric range.

### expanded_uncertainty

**In plain words:** Tells you the wide range around your result that holds the true value with the chance you want. It is the number that you report with a result.

**Inputs:**
- `u_c`: the combined standard uncertainty, in the unit of the result. It must be finite and not negative.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity is allowed.

**Result:** The expanded uncertainty, in the unit of the result.

**It fails when:** `u_c` is negative or not finite, `p` is outside 0 to 1, or `nu` is NaN or not positive.

**Method:** It multiplies `u_c` by the coverage factor.

### coverage_probability

**In plain words:** Tells you how likely it is that the true value is inside a range of a given width. It is the opposite of `coverage_factor`.

**Inputs:**
- `k`: the coverage factor, with no unit. It must not be negative. Infinity is allowed.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity is allowed.

**Result:** The coverage probability, from 0 to 1. A `k` of infinity gives 1.

**It fails when:** `k` is negative or NaN, or `nu` is NaN or not positive.

**Method:** It takes the probability that a Student t value, or a normal value, lies between minus `k` and `k`.

### uncertainty_budget

**In plain words:** Does the whole job in one call. It finds the result, its uncertainty and the range to report. Use it when you want one answer and not each step.

**Inputs:**
- `model`: your model, written with the `Model` trait.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative.
- `nu`: the degrees of freedom of each input, with no unit. Each must be greater than 0. Infinity is allowed.
- `r`: the correlation matrix, or none. If you give it, every `nu` must be infinity.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `work`: a work list of dual numbers, as long as `x`.
- `c`: an output list, as long as `x`, for the sensitivity coefficients.

**Result:** A budget with the result `y`, the combined standard uncertainty, the effective degrees of freedom, the coverage factor and the expanded uncertainty.

**It fails when:** any step below it fails, or when you give a correlation matrix and a finite degrees-of-freedom value.

**Method:** It runs the sensitivity, combination, degrees-of-freedom and coverage steps in this order.

## Random numbers and Monte Carlo

### uniform_open

**In plain words:** Turns random bits into a random number between 0 and 1. The number is never exactly 0 and never exactly 1.

**Inputs:**
- `bits`: 64 random bits as an unsigned integer. Any value is allowed.

**Result:** A number strictly between 0 and 1, with no unit.

**It fails when:** it never fails.

**Method:** It uses the top bits of the integer and adds one half, so that the value is exact.

### sample

**In plain words:** Draws one random value from a distribution that you describe. Use it to try one possible value of an input.

**Inputs:**
- `distribution`: one of normal (mean and standard deviation), rectangular (lower and upper), triangular (lower, mode and upper), arcsine (lower and upper) or Student t (mean, scale and degrees of freedom). The numbers are in the unit of the quantity.
- `rng`: your random source.

**Result:** One random value, in the unit of the quantity.

**It fails when:** a number is not finite, a standard deviation or scale is negative, `upper` is not greater than `lower`, the mode is outside the bounds, the degrees of freedom are not positive, or a gamma draw does not converge.

**Method:** It uses the Box-Muller method for the normal distribution and the Marsaglia-Tsang method for the gamma draw of the Student t distribution.

### mc_summary

**In plain words:** Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. Use it when you ran the trials yourself.

**Inputs:**
- `values`: the model values of all trials, in the unit of the result. Each must be finite. The function sorts the list in place. You need enough values for the chosen `p`.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.

**Result:** The mean, the standard uncertainty, and the ends of the symmetric range and of the shortest range.

**It fails when:** a value is not finite, `p` is outside 0 to 1, or the list is too short for `p`.

**Method:** It sorts the values, finds the mean and standard deviation, and reads the range ends from the sorted list.

### monte_carlo_fixed

**In plain words:** Finds the uncertainty of a result by trying a fixed number of random inputs. Use it when the simple method does not fit your model.

**Inputs:**
- `model`: your model, written with the `Model` trait.
- `inputs`: one distribution for each input. The list must have at least one value. The inputs are independent.
- `rng`: your random source.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `x`: a work list as long as `inputs`.
- `values`: a list for the model values. Its length is the number of trials.

**Result:** A summary with the mean, the standard uncertainty and the ranges, in the unit of the result.

**It fails when:** `inputs` is empty, a list has the wrong length, `p` is outside 0 to 1, a distribution is not valid, the model gives a value that is not finite, or `values` is too short for `p`.

**Method:** It draws each input, runs the model, and summarises all values with `mc_summary`.

### monte_carlo_adaptive

**In plain words:** Finds the uncertainty by trying batches of random inputs until the answer is stable. Use it when you do not know how many trials you need.

**Inputs:**
- `model`: your model, written with the `Model` trait.
- `inputs`: one distribution for each input. The list must have at least one value.
- `rng`: your random source.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `significant_digits`: how many digits must be stable, from 1 to 15.
- `x`: a work list as long as `inputs`.
- `values`: a list for the model values. Its length is the most trials the run can make.

**Result:** The summary, the number of trials, the number of batches and the numerical tolerance.

**It fails when:** `inputs` is empty, a list has the wrong length, `p` is outside 0 to 1, `significant_digits` is outside 1 to 15, a distribution is not valid, the model gives a value that is not finite, or `values` is too short to reach the stable answer.

**Method:** It adds batches of 10,000 trials and stops when the results agree to the digits you asked for.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
