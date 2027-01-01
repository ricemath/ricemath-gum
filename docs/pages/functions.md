# ricemath-gum

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-gum/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-gum/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-gum/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-gum/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-gum/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-gum/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-gum/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-gum/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-gum/blob/main/vb/README.md)

## In plain words

Every measurement is a little wrong. This library tells you how wrong a result can be, so that other people can trust it.

**What you can do with it:**

- Find how uncertain a result is when each input has its own <abbr title="a number that says how far a value can be from the true value">uncertainty</abbr> and the inputs are <abbr title="the error of one input tells you nothing about the error of another">independent</abbr>: [combined_standard_uncertainty](#combined_standard_uncertainty).
- Do the same when some inputs are linked, with a [correlation](https://en.wikipedia.org/wiki/Correlation) table or a [covariance](https://en.wikipedia.org/wiki/Covariance_matrix) table: [combined_standard_uncertainty_correlated](#combined_standard_uncertainty_correlated) and [combined_standard_uncertainty_covariance](#combined_standard_uncertainty_covariance).
- Get the <abbr title="how much the result changes when one input changes by one unit">sensitivity</abbr> of a result to each input from your own <abbr title="the rule that turns the input values into the result">model</abbr>, with no step size to choose: [sensitivity_coefficients](#sensitivity_coefficients).
- Handle a model that bends a lot, with <abbr title="extra terms that use the curvature of the model, not only its slope">second-order terms</abbr>: [mixed_derivatives](#mixed_derivatives) and [second_order_standard_uncertainty](#second_order_standard_uncertainty).
- Turn an uncertainty into a range that holds the true value with the chance you choose, such as 95 in 100 (the <abbr title="the chance that the true value is inside the range">coverage probability</abbr>): [coverage_factor](#coverage_factor) and [expanded_uncertainty](#expanded_uncertainty).
- Do the whole job in one call: [uncertainty_budget](#uncertainty_budget).
- Check the answer by trying many random inputs: [monte_carlo_fixed](#monte_carlo_fixed) and [monte_carlo_adaptive](#monte_carlo_adaptive).

**Who uses it:**

- Calibration laboratories ([metrology](https://en.wikipedia.org/wiki/Metrology)) report a measured value with an uncertainty that a customer can check.
- Mechanical and electrical engineers find how the <abbr title="the allowed error of a part">tolerance</abbr> of each part affects a final dimension or a final reading.
- Physicists and chemists write the error bar of a result that they compute from several measured values.
- Quality engineers decide whether a measured part is inside its limits when the measurement itself is uncertain.

**Main topics:**

- [Measurement uncertainty](https://en.wikipedia.org/wiki/Measurement_uncertainty): a number that says how far a measured value can be from the true value.
- [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): how the uncertainty of the inputs becomes the uncertainty of the result.
- [The GUM](https://en.wikipedia.org/wiki/Guide_to_the_expression_of_uncertainty_in_measurement): the standard guide that this library follows.
- [Automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation) with [dual numbers](https://en.wikipedia.org/wiki/Dual_number): how the library gets exact sensitivities from your model.
- [Degrees of freedom](https://en.wikipedia.org/wiki/Degrees_of_freedom_(statistics)) and the [Welch-Satterthwaite equation](https://en.wikipedia.org/wiki/Welch%E2%80%93Satterthwaite_equation): how much data supports the uncertainty.
- [The normal distribution](https://en.wikipedia.org/wiki/Normal_distribution) and [Student's t distribution](https://en.wikipedia.org/wiki/Student%27s_t-distribution): the curves that give the range around the result.
- [The Monte Carlo method](https://en.wikipedia.org/wiki/Monte_Carlo_method): finding the uncertainty by trying many random inputs.

**A small example.** You measure a box that is 2 m long and 3 m wide. The length is wrong by about 0.1 m. The width is wrong by about 0.2 m. The area is 6 square metres. The sensitivity of the area to the length is 3 (the width). The sensitivity to the width is 2 (the length). The library gives the combined standard uncertainty of the area:

```rust
use ricemath_gum::combined_standard_uncertainty;
let uc = combined_standard_uncertainty(&[3.0_f64, 2.0], &[0.1, 0.2])?;
// uc is 0.5 square metres
```

The result is 0.5 square metres. If the lengths come from only 10 measurements, [expanded_uncertainty](#expanded_uncertainty) with a probability of 0.95 and 10 degrees of freedom gives a range of about plus and minus 1.11 square metres (0.5 times the <abbr title="the number that you multiply the combined standard uncertainty by to get a wider range">coverage factor</abbr> 2.228).

![Right triangle: the two uncertainty parts 0.3 and 0.4 of the box example combine to 0.5](../images/gum-right-triangle.svg)

## Words to know

Each term links to its English Wikipedia article. Some terms in the text above also show a hover definition when you point at them.

- **[Uncertainty](https://en.wikipedia.org/wiki/Measurement_uncertainty):** a number that says how far a measured value can be from the true value.
- **[Standard uncertainty](https://en.wikipedia.org/wiki/Measurement_uncertainty):** the uncertainty of one value, written as one standard deviation.
- **[Standard deviation](https://en.wikipedia.org/wiki/Standard_deviation):** a number that says how much repeated values spread around their mean.
- **[Mean](https://en.wikipedia.org/wiki/Arithmetic_mean):** the sum of the values, divided by how many values you have.
- **[Combined standard uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty):** the uncertainty of the final result, made from the uncertainty of each input.
- **[Expanded uncertainty](https://en.wikipedia.org/wiki/Measurement_uncertainty):** the combined standard uncertainty times a coverage factor. It gives a wider range.
- **[Coverage probability](https://en.wikipedia.org/wiki/Coverage_probability):** how likely it is that the true value is inside the range. A value of 0.95 means 95 in 100.
- **[Coverage factor](https://en.wikipedia.org/wiki/Measurement_uncertainty):** the number that turns the combined standard uncertainty into the expanded uncertainty.
- **[Sensitivity coefficient](https://en.wikipedia.org/wiki/Sensitivity_analysis):** how much the result changes when one input changes by one unit. It is a partial derivative.
- **[Degrees of freedom](https://en.wikipedia.org/wiki/Degrees_of_freedom_(statistics)):** a number that says how much data supports an uncertainty. More data gives a higher number.
- **[Effective degrees of freedom](https://en.wikipedia.org/wiki/Welch%E2%80%93Satterthwaite_equation):** one degrees-of-freedom number for the final result.
- **[Type A](https://en.wikipedia.org/wiki/Measurement_uncertainty):** an uncertainty that you find from repeated measurements.
- **[Type B](https://en.wikipedia.org/wiki/Measurement_uncertainty):** an uncertainty that you find from other facts, such as a certificate or the limits of a device.
- **[Correlation](https://en.wikipedia.org/wiki/Correlation):** a link between two inputs. They tend to be wrong in the same way, or in opposite ways.
- **[Covariance](https://en.wikipedia.org/wiki/Covariance):** a number that says how two inputs vary together. A table of covariances is a covariance matrix.
- **[Normal distribution](https://en.wikipedia.org/wiki/Normal_distribution):** the bell-shaped spread of values that many measurements follow.
- **[Student t distribution](https://en.wikipedia.org/wiki/Student%27s_t-distribution):** a bell-shaped spread with heavier tails. You use it when you have little data.
- **[Quantile](https://en.wikipedia.org/wiki/Quantile):** the value below which a given share of all values falls.
- **[Cumulative probability](https://en.wikipedia.org/wiki/Cumulative_distribution_function):** the chance that a value is at or below a given number.
- **[Dual number](https://en.wikipedia.org/wiki/Dual_number):** a number that carries its own rate of change. The library uses it to find exact sensitivity coefficients.
- **[Jet](https://en.wikipedia.org/wiki/Taylor_series):** like a dual number, but it carries more rates of change, up to order three. It is a short Taylor polynomial.
- **[Monte Carlo method](https://en.wikipedia.org/wiki/Monte_Carlo_method):** a way to find an uncertainty by trying many random values and looking at the results.
- **[Random source](https://en.wikipedia.org/wiki/Pseudorandom_number_generator):** the thing that gives random numbers. You give it to the library, so you can repeat a run.
- **[Model](https://en.wikipedia.org/wiki/Mathematical_model):** the rule that turns the input values into the result.
- **[GUM](https://en.wikipedia.org/wiki/Guide_to_the_expression_of_uncertainty_in_measurement):** the Guide to the Expression of Uncertainty in Measurement. It is the standard method that this library follows.

## How the parts fit together

The library has two routes to an uncertainty. Pick one, or use both and compare.

![Map of the library: the GUM formula route in one row and the Monte Carlo route in another](../images/gum-flow.svg)

**Route 1: the GUM formula (first order).** The usual order of calls is this:

- **Sensitivities.** [sensitivity_coefficients](#sensitivity_coefficients) runs your model and gives the value `y` and one coefficient for each input. You can type the coefficients by hand instead.
- **Combine.** Give the coefficients and the standard uncertainties to [combined_standard_uncertainty](#combined_standard_uncertainty). Use [the correlated form](#combined_standard_uncertainty_correlated) or [the covariance form](#combined_standard_uncertainty_covariance) when inputs are linked. Use [second_order_standard_uncertainty](#second_order_standard_uncertainty) instead when the model bends a lot (it uses [mixed_derivatives](#mixed_derivatives)).
- **Degrees of freedom.** [type_b_degrees_of_freedom](#type_b_degrees_of_freedom) gives the number for one input that has no repeated measurements. [effective_degrees_of_freedom](#effective_degrees_of_freedom) joins them into one number.
- **Range.** [coverage_factor](#coverage_factor) gives `k` from the probability and the degrees of freedom. [expanded_uncertainty](#expanded_uncertainty) multiplies `k` by the combined uncertainty. [coverage_probability](#coverage_probability) goes the other way.
- **All in one.** [uncertainty_budget](#uncertainty_budget) does these steps in this order and returns every number.

**The distribution tools.** [normal_cdf](#normal_cdf) and [normal_quantile](#normal_quantile), and [student_t_cdf](#student_t_cdf) and [student_t_quantile](#student_t_quantile), are the base of the coverage functions. You rarely call them yourself.

**Route 2: Monte Carlo.** Use it when the model is far from a straight line, or to check route 1.

- **Draw.** [sample](#sample) draws one value of one input from a distribution. It gets its random bits through [uniform_open](#uniform_open) from your random source.
- **Run.** [monte_carlo_fixed](#monte_carlo_fixed) runs the model for a number of trials that you choose. [monte_carlo_adaptive](#monte_carlo_adaptive) adds batches until the answer is stable.
- **Summarise.** [mc_summary](#mc_summary) turns a list of model values into a mean, an uncertainty and a range. Both Monte Carlo functions call it.

![Two bell curves, normal and Student t with 10 degrees of freedom, with their 95 percent coverage factors 1.960 and 2.228](../images/gum-coverage.svg)

**Number types.** Each function `name` takes `f64`. For `f32`, call the same function with `f32` values: it rounds one time, at the end of the calculation. A `name_u` form takes measured numbers and gives the value with its standard deviation (module `uncertain_rest`, `Measured` of the crate `ricemath-core`); the list gives the reason for each missing form. A `name_ratio` form takes integers and exact ratios such as `(1, 3)`. When the list gives a formula of `+ - * /` and whole powers, the ratio result is exact and is a `Fraction`; otherwise it is the `f64` result. A 64-bit integer that `f64` cannot hold (above 2^53) is an error.

Examples, with their output:

- `normal_cdf(1.0_f64)` gives `Ok(0.841344746068543)`.
- `normal_cdf(1.0_f32)` gives `Ok(0.8413447)`.
- `normal_cdf_ratio((1, 3))` gives `Ok(0.6305586598182363)`.
- `z_score_ratio(7_i32, 1_u32, 4_i64)` gives `Ok(Fraction { num: 3, den: 2 })`, which is exact.

The list of all forms is in `docs/number-forms.tsv`.

## Combine uncertainties

### combined_standard_uncertainty

**In plain words:** Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. Use it when the inputs are not linked to each other.

**More detail:** Each input adds one part to the result: its sensitivity coefficient times its standard uncertainty. The parts add like the sides of a right triangle. Square each part, add the squares and take the square root. This is the first-order [law of propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) of the GUM. The code first divides by the largest part, so the squares do not overflow or underflow early. With `c = (3, 2)` and `u = (0.1, 0.2)` the result is 0.5, the long side of a 0.3 and 0.4 triangle.

**How it fits:** Get `c` from [sensitivity_coefficients](#sensitivity_coefficients) or type it by hand. Use [the correlated form](#combined_standard_uncertainty_correlated) or [the covariance form](#combined_standard_uncertainty_covariance) for linked inputs. Pass the result to [expanded_uncertainty](#expanded_uncertainty).

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite. The list must have at least one value.
- `u`: the standard uncertainties of the inputs, in the unit of each input. Each must be finite and not negative. The list must be as long as `c`.

**Result:** The combined standard uncertainty, in the unit of the result.

**It fails when:** an input is not finite (NaN or infinity), a standard uncertainty is negative, a list is empty, or the lists have different lengths.

**Method:** It adds the squares of each coefficient times its uncertainty and takes the square root.

**Sources:** <!-- bib:start --> JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement, 5.1.2, eq. (10), p. 19 (read directly). Method: docs/methods/combine.md#combined_standard_uncertainty. <!-- bib:end -->

### combined_standard_uncertainty_correlated

**In plain words:** Tells you how uncertain a result is when some inputs are linked to each other. You give the strength of each link as a correlation number.

**More detail:** Linked inputs add cross terms to the sum. Each pair of inputs adds the product of two coefficients, two uncertainties and their [correlation](https://en.wikipedia.org/wiki/Correlation). A correlation of 1 means the two inputs are wrong in the same way. A correlation of 0 adds nothing, and then the result equals the independent form. For `y = x1 - x2` with two inputs of 0.5 and a correlation of 1, the errors cancel and the result is 0. The code checks that the matrix is a true correlation matrix, and it fails when the variance would be negative.

**How it fits:** Use it instead of [combined_standard_uncertainty](#combined_standard_uncertainty) when you know correlations. Use [the covariance form](#combined_standard_uncertainty_covariance) when you have covariances. [uncertainty_budget](#uncertainty_budget) calls it when you give `r`.

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative.
- `r`: the correlation matrix, with no unit, as a flat list row by row. It must hold n times n values. Each value is from -1 to 1, the matrix is symmetric, and the diagonal is 1.

**Result:** The combined standard uncertainty, in the unit of the result.

**It fails when:** an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is not 1, a value is outside -1 to 1, or the matrix gives a negative variance.

**Method:** It adds the products of two coefficients, two uncertainties and their correlation for every pair of inputs, then takes the square root.

**Sources:** <!-- bib:start --> JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement, 5.2.2, eqs. (14)-(16), p. 21 (read directly). Method: docs/methods/combine.md#combined_standard_uncertainty_correlated. <!-- bib:end -->

### combined_standard_uncertainty_covariance

**In plain words:** Tells you how uncertain a result is when you know the covariance table of the inputs. Use it when you have covariances and not correlations.

**More detail:** This is the same sum as the correlated form, but the matrix holds [covariances](https://en.wikipedia.org/wiki/Covariance_matrix) and not correlations. The diagonal holds the variances, which are the squares of the standard uncertainties. An off-diagonal value `v_ij` equals `u_i u_j r_ij`. For `y = x1 + x2` with variances 4 and 9 and a covariance of 3, the result is the square root of 4 + 9 + 6, which is about 4.36. The code fails when the matrix is not symmetric or when the variance would be negative.

**How it fits:** Use [the correlated form](#combined_standard_uncertainty_correlated) when you have `u` and correlations. Use [combined_standard_uncertainty](#combined_standard_uncertainty) when the inputs are independent.

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `v`: the covariance matrix as a flat list row by row, in the product of the units of the two inputs. It must hold n times n values. It is symmetric, and the diagonal values are not negative.

**Result:** The combined standard uncertainty, in the unit of the result.

**It fails when:** an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is negative, or the matrix gives a negative variance.

**Method:** It adds the products of two coefficients and their covariance for every pair of inputs, then takes the square root.

**Sources:** <!-- bib:start --> JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement, 5.2.2, eq. (13), p. 21 (read directly). Method: docs/methods/combine.md#combined_standard_uncertainty_covariance. <!-- bib:end -->

## Find sensitivities

### sensitivity_coefficients

**In plain words:** Tells you how much the result changes when you change one input a little. It does this for every input, and it also gives you the result itself. You write the model one time and the library does the rest.

**More detail:** A sensitivity coefficient is the [partial derivative](https://en.wikipedia.org/wiki/Partial_derivative) of the result with respect to one input. The library gets it with [automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation). A [dual number](https://en.wikipedia.org/wiki/Dual_number) holds a value and its derivative, and each step of your model updates both by the chain rule. The library runs the model once for each input and sets that input's derivative to 1. The derivatives are exact up to rounding, and no step size is needed. For `y = x²` at `x = 3` the value is 9 and the coefficient is 6. You must write the model with the `Scalar` trait.

**How it fits:** Call it first, then give `c` to [combined_standard_uncertainty](#combined_standard_uncertainty) or one of its forms. For derivatives of higher order use [mixed_derivatives](#mixed_derivatives). [uncertainty_budget](#uncertainty_budget) calls it for you.

**Inputs:**
- `model`: your model, written with the `Model` trait.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `work`: a work list of dual numbers, as long as `x`.
- `c`: an output list, as long as `x`. The function writes the coefficients here.

**Result:** The value of the model at `x`, in the unit of the result. The function also fills `c`.

**It fails when:** an input is not finite, `x` is empty, a buffer has the wrong length, or the model gives a value that is not finite.

**Method:** It runs the model once for each input with dual numbers, which gives exact derivatives and needs no step size.

**Sources:** <!-- bib:start --> JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement, 5.1.3, eq. (11b) and note 1, p. 19 (read directly). Method: docs/methods/dual.md#sensitivity_coefficients. <!-- bib:end -->

### mixed_derivatives

**In plain words:** Tells you how the result changes when you change two inputs together. You need it when the first-order sensitivities are not enough.

**More detail:** A [jet](https://en.wikipedia.org/wiki/Taylor_series) is a short Taylor polynomial in two directions, up to order three. It has 10 coefficients. One run of the model with jets gives the value, both first derivatives, the three second derivatives and the four third derivatives for inputs `i` and `j`. The result holds fields such as `d_i`, `d_ij` and `d_iij`. For `y = x²` at 1.5 the second derivative `d_ii` is 2. When `i` and `j` are the same input, every field is a derivative along that one input.

**How it fits:** [sensitivity_coefficients](#sensitivity_coefficients) is cheaper when you need only first derivatives. [second_order_standard_uncertainty](#second_order_standard_uncertainty) calls this function for every pair of inputs.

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

**More detail:** The first-order formula treats the model as a straight line near the inputs. When the model bends, that formula can be too small. This function adds the terms that come from the second and third derivatives, as the GUM gives them for independent normal inputs. For `y = x0 x1` at `(0, 0)` with `u = (0.5, 2)` the first-order result is 0, and the second-order result is 1. The cost is one model run for each pair of inputs, which is `n²` runs. The function does not handle correlated inputs.

**How it fits:** Use it instead of [combined_standard_uncertainty](#combined_standard_uncertainty) for a bent model. It calls [mixed_derivatives](#mixed_derivatives). [monte_carlo_adaptive](#monte_carlo_adaptive) is another way to check a model that bends a lot.

**Inputs:**
- `model`: your model, written with the `Model` trait.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative. The list must be as long as `x`.
- `work`: a work list of jets, as long as `x`.

**Result:** The combined standard uncertainty with second-order terms, in the unit of the result.

**It fails when:** an input is not finite, a list is empty or has the wrong length, a standard uncertainty is negative, or the result is not a real number.

**Method:** It adds the second derivatives of the model to the first-order sum, using jets.

**Sources:** <!-- bib:start --> JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement, 5.1.2, note following eq. (10), p. 19 (read directly). Method: docs/methods/second_order.md#second_order_standard_uncertainty. <!-- bib:end -->

## Degrees of freedom

### effective_degrees_of_freedom

**In plain words:** Tells you how much data supports the final uncertainty. You need it to choose the right coverage factor when some inputs come from few measurements.

**More detail:** Each input has its own degrees of freedom, which say how much data supports it. The result needs one number. The [Welch-Satterthwaite formula](https://en.wikipedia.org/wiki/Welch%E2%80%93Satterthwaite_equation) gives it. It uses the contribution of each input, `|c_i| u_i`. An input with infinite degrees of freedom is exactly known and adds nothing to the sum. A single input keeps its own number: 7 stays 7. The result can be infinity, and it fails when every contribution is zero. The formula is for independent inputs.

**How it fits:** Call it after the combine step and before [coverage_factor](#coverage_factor). Use [type_b_degrees_of_freedom](#type_b_degrees_of_freedom) to find `nu` for an input that has no repeated measurements.

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative.
- `nu`: the degrees of freedom of each input, with no unit. Each must be greater than 0. Infinity is allowed.

**Result:** The effective degrees of freedom, with no unit. It can be infinity.

**It fails when:** an input is not finite (except infinity in `nu`), a standard uncertainty is negative, a degrees-of-freedom value is zero or negative, a list is empty or has the wrong length, or all contributions are zero.

**Method:** It uses the Welch-Satterthwaite formula, which divides the fourth power of the combined uncertainty by the sum of each contribution to the fourth power over its degrees of freedom.

**Sources:** <!-- bib:start --> The Generalization of `Student's' Problem when Several Different Population Variances are Involved, missing (not read); An Approximate Distribution of Estimates of Variance Components, missing (not read); JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement, G.4.1, eq. (G.2b), p. 73 (read directly). Method: docs/methods/welch.md#effective_degrees_of_freedom. <!-- bib:end -->

### type_b_degrees_of_freedom

**In plain words:** Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. You say how sure you are of that uncertainty.

**More detail:** A Type B uncertainty comes from a certificate or a device limit, so it has no count of measurements. The GUM says to judge how well you know the uncertainty itself. If you think it is right within 25 percent, the relative uncertainty is 0.25. The degrees of freedom are then 1 divided by 2 times that ratio squared. For a ratio of 0.5 the result is 2. A ratio of 0 means an exactly known uncertainty and gives infinity.

**How it fits:** Give the result as an entry of `nu` to [effective_degrees_of_freedom](#effective_degrees_of_freedom) or to [uncertainty_budget](#uncertainty_budget).

**Inputs:**
- `relative_uncertainty`: how uncertain the uncertainty itself is, as a fraction with no unit. It must be finite and not negative. A value of 0.25 means 25 percent.

**Result:** The degrees of freedom, with no unit. A value of 0 gives infinity.

**It fails when:** the input is not finite or is negative, or the result is too large to store.

**Method:** It divides 1 by two times the square of the relative uncertainty.

**Sources:** <!-- bib:start --> JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement, G.4.2, eq. (G.3), p. 74; G.4.3, p. 74 (read directly). Method: docs/methods/welch.md#type_b_degrees_of_freedom. <!-- bib:end -->

## Normal and Student t distributions

### normal_cdf

**In plain words:** Tells you how likely it is that a normal value is at or below a given number. The number is counted in standard deviations from the mean.

**More detail:** The input is a [z value](https://en.wikipedia.org/wiki/Standard_score): how many standard deviations a value is from the mean. For a value that is not standard, first compute `z = (value - mean) / standard deviation`. The result is the area under the [normal curve](https://en.wikipedia.org/wiki/Normal_distribution) to the left of `z`. For `z = 1` the result is about 0.8413. The code uses the [complementary error function](https://en.wikipedia.org/wiki/Error_function), so the lower tail keeps its accuracy. For an upper tail call `normal_cdf(-z)`.

**How it fits:** [normal_quantile](#normal_quantile) is the inverse. [student_t_cdf](#student_t_cdf) is the same idea for little data. [coverage_probability](#coverage_probability) gives the two-sided probability.

**Inputs:**
- `z`: the value, in standard deviations, with no unit. It can be any number, and it can be infinity. It cannot be NaN.

**Result:** The cumulative probability, from 0 to 1.

**It fails when:** `z` is NaN.

**Method:** It evaluates the normal distribution function with the error function.

**Sources:** <!-- bib:start --> JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement, missing (not read). Method: docs/methods/normal.md#normal_cdf. <!-- bib:end -->

### normal_quantile

**In plain words:** Tells you which value has a given share of the normal values below it. It is the opposite of `normal_cdf`.

**More detail:** This function answers the question the other way round: which `z` has the probability `p` below it? For `p = 0.975` the result is about 1.960. That is the coverage factor of a 95 percent range, because the 2.5 percent in each tail leave 95 percent in the middle. The code solves the equation in the smaller tail with [Newton](https://en.wikipedia.org/wiki/Newton%27s_method) steps, and uses [bisection](https://en.wikipedia.org/wiki/Bisection_method) when a step leaves the safe bracket. It stops after 100 steps with a no-convergence error.

**How it fits:** [normal_cdf](#normal_cdf) is the inverse. [student_t_quantile](#student_t_quantile) is the version for little data. [coverage_factor](#coverage_factor) takes the two-sided case for you.

**Inputs:**
- `p`: the cumulative probability, with no unit. It must be finite and strictly between 0 and 1.

**Result:** The value, in standard deviations, with no unit.

**It fails when:** `p` is not finite, or is 0 or 1 or outside that range.

**Method:** It inverts the normal distribution function with Newton steps in the smaller tail, and it uses bisection when a step leaves the safe bracket.

**Sources:** <!-- bib:start --> JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement, missing (not read). Method: docs/methods/normal.md#normal_quantile. <!-- bib:end -->

### student_t_cdf

**In plain words:** Tells you how likely it is that a Student t value is at or below a given number. Use it when you have little data.

**More detail:** The [Student t distribution](https://en.wikipedia.org/wiki/Student%27s_t-distribution) looks like the normal curve, but it has heavier tails. It fits the case where you estimate the spread from few measurements. The shape depends on the degrees of freedom `nu`. A low `nu` gives heavy tails. A high `nu` gives nearly the normal curve. The code finds the probability with the [regularized incomplete beta function](https://en.wikipedia.org/wiki/Beta_function#Incomplete_beta_function). It works in `f64` and rounds once to your number type.

**How it fits:** [student_t_quantile](#student_t_quantile) is the inverse. Use [normal_cdf](#normal_cdf) when `nu` is infinite. [coverage_probability](#coverage_probability) gives the two-sided probability.

**Inputs:**
- `t`: the value, with no unit. It must not be NaN.
- `nu`: the degrees of freedom, with no unit. It must be finite and greater than 0. It can be a fraction.

**Result:** The cumulative probability, from 0 to 1.

**It fails when:** `t` is NaN, `nu` is not finite, `nu` is zero or negative, or the calculation does not converge.

**Method:** It uses the regularized incomplete beta function.

### student_t_quantile

**In plain words:** Tells you which Student t value has a given share of the values below it. It is the opposite of `student_t_cdf`.

**More detail:** This function finds the `t` value that has probability `p` below it, for `nu` degrees of freedom. For `p = 0.975` and `nu = 10` the result is about 2.228. That is the 95 percent coverage factor for 10 degrees of freedom. It is larger than the normal value 1.960, because little data means more doubt. The code uses Newton steps in the smaller tail and fails after 200 steps without a result.

**How it fits:** [student_t_cdf](#student_t_cdf) is the inverse. [normal_quantile](#normal_quantile) is the limit for infinite `nu`. [coverage_factor](#coverage_factor) uses this function for you.

**Inputs:**
- `p`: the cumulative probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be finite and greater than 0.

**Result:** The t value, with no unit.

**It fails when:** `p` is outside 0 to 1, `nu` is not finite or is not positive, or the calculation does not converge.

**Method:** It searches for the value whose cumulative probability equals `p`.

## Coverage and budgets

### coverage_factor

**In plain words:** Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. Use 0.95 for the usual range of 95 in 100.

**More detail:** The coverage factor `k` is the number by which you multiply the combined standard uncertainty to get a range with the chance `p`. The range is symmetric: `p` of the values lie between minus `k` and plus `k`. The library takes the quantile at `(1 + p) / 2` from the Student t curve. For infinite `nu` it takes it from the normal curve. For `p = 0.95` and `nu = 10`, `k` is about 2.228. Pass `0.95` and not `95`. In `f32`, a `p` very near 1 can round to 1 and fail.

**How it fits:** Get `nu` from [effective_degrees_of_freedom](#effective_degrees_of_freedom). Multiply by the result of [combined_standard_uncertainty](#combined_standard_uncertainty), or call [expanded_uncertainty](#expanded_uncertainty) to do that. [coverage_probability](#coverage_probability) is the inverse.

**Inputs:**
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity selects the normal distribution.

**Result:** The coverage factor k, with no unit.

**It fails when:** `p` is outside 0 to 1 or is not finite, `nu` is NaN or is not positive, or the calculation does not converge.

**Method:** It takes the quantile of the Student t distribution, or of the normal distribution for infinite `nu`, for a symmetric range.

**Sources:** <!-- bib:start --> JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement, G.3.2, eqs. (G.1a)-(G.1d), p. 72; G.3.4 and note, p. 73 (read directly). Method: docs/methods/coverage.md#coverage_factor. <!-- bib:end -->

### expanded_uncertainty

**In plain words:** Tells you the wide range around your result that holds the true value with the chance you want. It is the number that you report with a result.

**More detail:** The expanded uncertainty `U` is the half-width of the range that you report: `U = k × u_c`. You can say that the true value lies in `y ± U` with the chance `p`. For `u_c = 0.5`, `p = 0.95` and `nu = 10`, `U` is about 1.114 in the unit of the result. Pass the combined standard uncertainty, not a value that is already expanded.

**How it fits:** Call it after [combined_standard_uncertainty](#combined_standard_uncertainty) and [effective_degrees_of_freedom](#effective_degrees_of_freedom). It uses [coverage_factor](#coverage_factor). [uncertainty_budget](#uncertainty_budget) gives `U` with all earlier steps.

**Inputs:**
- `u_c`: the combined standard uncertainty, in the unit of the result. It must be finite and not negative.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity is allowed.

**Result:** The expanded uncertainty, in the unit of the result.

**It fails when:** `u_c` is negative or not finite, `p` is outside 0 to 1, or `nu` is NaN or not positive.

**Method:** It multiplies `u_c` by the coverage factor.

**Sources:** <!-- bib:start --> JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement, 6.2.1, eq. (18), p. 23; G.3.2, eq. (G.1d), p. 72 (read directly). Method: docs/methods/coverage.md#expanded_uncertainty. <!-- bib:end -->

### coverage_probability

**In plain words:** Tells you how likely it is that the true value is inside a range of a given width. It is the opposite of `coverage_factor`.

**More detail:** This function answers: if I use a range of plus and minus `k` times `u_c`, how likely is it to hold the true value? It is the central probability `1 - 2 F(-k)` of the Student t curve, or of the normal curve for infinite `nu`. For `k = 2.228` and `nu = 10` the result is about 0.95. Pass `k = U / u_c` and not `U`. A `k` of 0 gives 0 and a `k` of infinity gives 1.

**How it fits:** It is the inverse of [coverage_factor](#coverage_factor). It uses [student_t_cdf](#student_t_cdf) and [normal_cdf](#normal_cdf).

**Inputs:**
- `k`: the coverage factor, with no unit. It must not be negative. Infinity is allowed.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity is allowed.

**Result:** The coverage probability, from 0 to 1. A `k` of infinity gives 1.

**It fails when:** `k` is negative or NaN, or `nu` is NaN or not positive.

**Method:** It takes the probability that a Student t value, or a normal value, lies between minus `k` and `k`.

**Sources:** <!-- bib:start --> JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement, G.3.2, eq. (G.1a), p. 72; G.3.4 note, p. 73 (read directly). Method: docs/methods/coverage.md#coverage_probability. <!-- bib:end -->

### uncertainty_budget

**In plain words:** Does the whole job in one call. It finds the result, its uncertainty and the range to report. Use it when you want one answer and not each step.

**More detail:** An <abbr title="a list of every number that leads to the final uncertainty">uncertainty budget</abbr> lists every number of a GUM result. This function gives them all: the result `y`, the combined standard uncertainty, the effective degrees of freedom, the coverage factor `k` and the expanded uncertainty. For `y = x1 x2` at `(2, 3)` with `u = (0.1, 0.2)` and exact input uncertainties, `y` is 6 and the coefficients are 3 and 2. Input degrees of freedom must be infinity when you give a correlation matrix. Infinite degrees of freedom select the normal curve.

**How it fits:** It calls [sensitivity_coefficients](#sensitivity_coefficients), [combined_standard_uncertainty](#combined_standard_uncertainty) (or [the correlated form](#combined_standard_uncertainty_correlated)), [effective_degrees_of_freedom](#effective_degrees_of_freedom) and [coverage_factor](#coverage_factor) in this order. Use [monte_carlo_adaptive](#monte_carlo_adaptive) to check the answer.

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

**Sources:** <!-- bib:start --> JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement, G.6.4, steps 1-4, p. 76; 6.2.1, eq. (18), p. 23 (read directly). Method: docs/methods/budget.md#uncertainty_budget. <!-- bib:end -->

## Random numbers and Monte Carlo

### uniform_open

**In plain words:** Turns random bits into a random number between 0 and 1. The number is never exactly 0 and never exactly 1.

**More detail:** Most random methods start from a uniform random number between 0 and 1. This function builds one from 64 random bits. It keeps the top 52 bits for `f64` (23 bits for `f32`) and adds one half, so the value is exact and never 0 or 1. The smallest `f64` value is `2^-53` and the largest is `1 - 2^-53`. Real random bits are needed: a plain counter gives values that stay near 0.

**How it fits:** [sample](#sample) calls it to draw from a distribution. Your {w('Pseudorandom_number_generator','random source')} gives the bits.

**Inputs:**
- `bits`: 64 random bits as an unsigned integer. Any value is allowed.

**Result:** A number strictly between 0 and 1, with no unit.

**It fails when:** it never fails.

**Method:** It uses the top bits of the integer and adds one half, so that the value is exact.

### sample

**In plain words:** Draws one random value from a distribution that you describe. Use it to try one possible value of an input.

**More detail:** The library offers five distributions. The normal and Student t curves suit repeated measurements. The [rectangular](https://en.wikipedia.org/wiki/Continuous_uniform_distribution), [triangular](https://en.wikipedia.org/wiki/Triangular_distribution) and [arcsine](https://en.wikipedia.org/wiki/Arcsine_distribution) curves describe an input that you know only by its limits. The library draws a normal value with the [Box-Muller method](https://en.wikipedia.org/wiki/Box%E2%80%93Muller_transform). A t value comes from a normal value and a [gamma](https://en.wikipedia.org/wiki/Gamma_distribution) draw. The run is repeatable: the same bits give the same values on every platform.

**How it fits:** It uses [uniform_open](#uniform_open) for its random numbers. [monte_carlo_fixed](#monte_carlo_fixed) and [monte_carlo_adaptive](#monte_carlo_adaptive) call it once for each input in each trial.

**Inputs:**
- `distribution`: one of normal (mean and standard deviation), rectangular (lower and upper), triangular (lower, mode and upper), arcsine (lower and upper) or Student t (mean, scale and degrees of freedom). The numbers are in the unit of the quantity.
- `rng`: your random source.

**Result:** One random value, in the unit of the quantity.

**It fails when:** a number is not finite, a standard deviation or scale is negative, `upper` is not greater than `lower`, the mode is outside the bounds, the degrees of freedom are not positive, or a gamma draw does not converge.

**Method:** It uses the Box-Muller method for the normal distribution and the Marsaglia-Tsang method for the gamma draw of the Student t distribution.

### mc_summary

**In plain words:** Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. Use it when you ran the trials yourself.

**More detail:** The model values of a Monte Carlo run are a sample of the result. This function sorts them and reads off the answer. The mean is the estimate and the standard deviation is the standard uncertainty. It gives two [coverage intervals](https://en.wikipedia.org/wiki/Coverage_probability) that hold the share `p` of the values. The symmetric interval leaves equal shares outside each end. The shortest interval is the narrowest one that holds that share. The ends are values from the sorted list, with no interpolation. The function fails when there are too few values for `p`.

**How it fits:** [monte_carlo_fixed](#monte_carlo_fixed) and [monte_carlo_adaptive](#monte_carlo_adaptive) call it. Call it yourself when you ran the trials another way.

**Inputs:**
- `values`: the model values of all trials, in the unit of the result. Each must be finite. The function sorts the list in place. You need enough values for the chosen `p`.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.

**Result:** The mean, the standard uncertainty, and the ends of the symmetric range and of the shortest range.

**It fails when:** a value is not finite, `p` is outside 0 to 1, or the list is too short for `p`.

**Method:** It sorts the values, finds the mean and standard deviation, and reads the range ends from the sorted list.

### monte_carlo_fixed

**In plain words:** Finds the uncertainty of a result by trying a fixed number of random inputs. Use it when the simple method does not fit your model.

**More detail:** The [Monte Carlo method](https://en.wikipedia.org/wiki/Monte_Carlo_method) of the GUM Supplement 1 does not use derivatives. It draws a random value for each input, runs the model, and repeats this many times. The spread of the model values is the uncertainty. It handles a model with any shape, and inputs with any of the five distributions. The inputs are independent. You choose the number of trials with the length of `values`, and a long list gives a more stable answer.

**How it fits:** Use [monte_carlo_adaptive](#monte_carlo_adaptive) when you do not know how many trials you need. It calls [sample](#sample) and [mc_summary](#mc_summary). Compare the result with [uncertainty_budget](#uncertainty_budget).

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

**More detail:** The method of the GUM Supplement 1 runs batches until the answer is stable. At least two batches run, and each batch has at least 10,000 trials. The code tracks four numbers from each batch: the estimate, the standard uncertainty and the two ends of the symmetric range. It stops when the scatter of those four numbers between batches is small enough for the `significant_digits` that you asked for. The result also holds the number of trials, the number of batches and the numerical tolerance. Asking for many digits can fill the `values` list, and then the function fails.

**How it fits:** Use [monte_carlo_fixed](#monte_carlo_fixed) when you want a set number of trials. It uses [sample](#sample) and [mc_summary](#mc_summary). Compare it with [uncertainty_budget](#uncertainty_budget).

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

**Method:** It adds batches of at least 10,000 trials and stops when the results agree to the digits you asked for.

### conformity_probability

**In plain words:** Tells you how likely it is that the true value is inside a tolerance, given a measured value and its standard uncertainty.

**More detail:** This is a conformity-assessment function: a test laboratory uses it to say pass or fail against a tolerance and to state the risk. All values have the unit of the measurand; probabilities have no unit.

**How it fits:** [nonconformance_probability](#nonconformance_probability), [decision](#decision), [acceptance_limits](#acceptance_limits).

**Inputs:**
- `y`: the measured value.
- `u`: the standard uncertainty, in the unit of `y`. It must be finite and greater than 0.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Use infinity for the normal distribution.
- `lower`, `upper`: the tolerance limits, in the unit of `y`. `lower` must be below `upper`. A limit of minus or plus infinity is one-sided.

**Result:** The probability, from 0 to 1.

**It fails when:** `y` or `u` is not finite, `u` is 0 or negative, `nu` is NaN or not above 0, or `lower` is NaN or not below `upper`.

**Method:** It takes the difference of the distribution function (normal or Student t) at the two limits, written in the nearer tail so that a small result keeps its relative accuracy. Derived from the definition of probability; JCGM 106 was not read.

**Example:**

```rust
use ricemath_gum::conformity::*;
let p = conformity_probability(0.0_f64, 1.0, f64::INFINITY, -2.0, 2.0)?; // about 0.9545
```

**Sources:** <!-- bib:start --> JCGM 106:2012, The role of measurement uncertainty in conformity assessment, missing (not read). Method: docs/methods/conformity.md#conformity_probability. <!-- bib:end -->

### nonconformance_probability

**In plain words:** Tells you how likely it is that the true value is outside a tolerance.

**More detail:** This is a conformity-assessment function: a test laboratory uses it to say pass or fail against a tolerance and to state the risk. All values have the unit of the measurand; probabilities have no unit.

**How it fits:** [conformity_probability](#conformity_probability) gives the probability inside.

**Inputs:**
- The same as [conformity_probability](#conformity_probability).

**Result:** The probability, from 0 to 1.

**It fails when:** The same as [conformity_probability](#conformity_probability).

**Method:** It adds the two tails directly, with no subtraction from 1.

**Example:**

```rust
use ricemath_gum::conformity::*;
let p = nonconformance_probability(0.0_f64, 1.0, f64::INFINITY, -2.0, 2.0)?; // about 0.0455
```

**Sources:** <!-- bib:start --> JCGM 106:2012, The role of measurement uncertainty in conformity assessment, missing (not read). Method: docs/methods/conformity.md#nonconformance_probability. <!-- bib:end -->

### acceptance_limits

**In plain words:** Gives the range of measured values for which the conformity probability is at least a chosen value.

**More detail:** This is a conformity-assessment function: a test laboratory uses it to say pass or fail against a tolerance and to state the risk. All values have the unit of the measurand; probabilities have no unit.

**How it fits:** [acceptance_limits_guarded](#acceptance_limits_guarded) takes a guard band width instead.

**Inputs:**
- `lower`, `upper`: the tolerance limits. A limit of minus or plus infinity is one-sided.
- `u`: the standard uncertainty, in the unit of the limits. It must be finite and greater than 0.
- `min_probability`: with no unit, strictly between 0 and 1.

**Result:** The two acceptance limits, `(A_L, A_U)`.

**It fails when:** `lower` is NaN or not below `upper`, `u` is not valid, `min_probability` is outside 0 to 1, or no measured value reaches the probability.

**Method:** One-sided: `A_U = upper - z u` with `z` the normal quantile of `min_probability`. Two-sided: bisection on the conformity probability above the midpoint, and the mirror image below.

**Example:**

```rust
use ricemath_gum::conformity::*;
let (a_lo, a_up) = acceptance_limits(-2.0_f64, 2.0, 0.5, 0.95)?; // about (-1.18, 1.18)
```

**Sources:** <!-- bib:start --> JCGM 106:2012, The role of measurement uncertainty in conformity assessment, missing (not read). Method: docs/methods/conformity.md#acceptance_limits. <!-- bib:end -->

### guard_band_simple

**In plain words:** Gives the width of a guard band as a multiple of the expanded uncertainty.

**More detail:** This is a conformity-assessment function: a test laboratory uses it to say pass or fail against a tolerance and to state the risk. All values have the unit of the measurand; probabilities have no unit.

**How it fits:** [acceptance_limits_guarded](#acceptance_limits_guarded) uses the width.

**Inputs:**
- `expanded_uncertainty`: finite and at least 0, in the unit of the measurand.
- `multiplier`: finite, with no unit. A negative value relaxes the acceptance.

**Result:** The width `w = multiplier * expanded_uncertainty`.

**It fails when:** `expanded_uncertainty` is negative or not finite, or `multiplier` is not finite.

**Method:** One multiplication.

**Example:**

```rust
use ricemath_gum::conformity::*;
let w = guard_band_simple(0.5_f64, 1.0)?; // 0.5
```

**Sources:** <!-- bib:start --> JCGM 106:2012, The role of measurement uncertainty in conformity assessment, missing (not read). Method: docs/methods/conformity.md#guard_band_simple. <!-- bib:end -->

### acceptance_limits_guarded

**In plain words:** Moves each tolerance limit inward by a guard band width.

**More detail:** This is a conformity-assessment function: a test laboratory uses it to say pass or fail against a tolerance and to state the risk. All values have the unit of the measurand; probabilities have no unit.

**How it fits:** [guard_band_simple](#guard_band_simple) makes the width.

**Inputs:**
- `lower`, `upper`: the tolerance limits.
- `w`: the guard band width, finite, in the unit of the limits. Negative widens the interval.

**Result:** The pair `(lower + w, upper - w)`.

**It fails when:** `lower` is NaN or not below `upper`, `w` is not finite, or `w` is so large that no interval is left.

**Method:** It adds `w` to the lower limit and subtracts it from the upper limit.

**Example:**

```rust
use ricemath_gum::conformity::*;
let (a_lo, a_up) = acceptance_limits_guarded(-2.0_f64, 2.0, 0.5)?; // (-1.5, 1.5)
```

**Sources:** <!-- bib:start --> JCGM 106:2012, The role of measurement uncertainty in conformity assessment, missing (not read). Method: docs/methods/conformity.md#acceptance_limits_guarded. <!-- bib:end -->

### decision

**In plain words:** Says accept or reject for a measured value by a chosen rule, and gives the conformity probability.

**More detail:** This is a conformity-assessment function: a test laboratory uses it to say pass or fail against a tolerance and to state the risk. All values have the unit of the measurand; probabilities have no unit.

**How it fits:** [acceptance_limits](#acceptance_limits) and [acceptance_limits_guarded](#acceptance_limits_guarded) give the limits of the rules.

**Inputs:**
- `y`, `u`, `lower`, `upper`: as in [conformity_probability](#conformity_probability), with the normal distribution.
- `rule`: `SimpleAcceptance`, `GuardBand(w)` or `MinProbability(p)`.

**Result:** A `DecisionResult` with `decision` (`Accept` or `Reject`) and `probability`.

**It fails when:** An input of [conformity_probability](#conformity_probability) is not valid, `w` is not finite, or `p` is outside 0 to 1.

**Method:** It computes the probability and compares `y` or the probability with the limit of the rule.

**Example:**

```rust
use ricemath_gum::conformity::*;
let r = decision(1.9_f64, 0.5, -2.0, 2.0, DecisionRule::GuardBand(0.5))?; // Reject
```

**Sources:** <!-- bib:start --> JCGM 106:2012, The role of measurement uncertainty in conformity assessment, missing (not read). Method: docs/methods/conformity.md#decision. <!-- bib:end -->

### measurement_capability_index

**In plain words:** Gives the tolerance width divided by four standard uncertainties.

**More detail:** This is a conformity-assessment function: a test laboratory uses it to say pass or fail against a tolerance and to state the risk. All values have the unit of the measurand; probabilities have no unit.

**How it fits:** [test_uncertainty_ratio](#test_uncertainty_ratio) uses the expanded uncertainty.

**Inputs:**
- `lower`, `upper`: finite tolerance limits, `lower` below `upper`.
- `u`: the standard uncertainty. It must be finite and greater than 0.

**Result:** `(upper - lower) / (4 u)`, with no unit.

**It fails when:** A limit is not finite, `lower` is not below `upper`, or `u` is not valid.

**Method:** The definition in common use; it was not read from a source.

**Example:**

```rust
use ricemath_gum::conformity::*;
let c = measurement_capability_index(-2.0_f64, 2.0, 0.5)?; // 2.0
```

**Sources:** <!-- bib:start --> JCGM 106:2012, The role of measurement uncertainty in conformity assessment, missing (not read). Method: docs/methods/conformity.md#measurement_capability_index. <!-- bib:end -->

### test_uncertainty_ratio

**In plain words:** Gives the tolerance width divided by two expanded uncertainties.

**More detail:** This is a conformity-assessment function: a test laboratory uses it to say pass or fail against a tolerance and to state the risk. All values have the unit of the measurand; probabilities have no unit.

**How it fits:** [measurement_capability_index](#measurement_capability_index) uses the standard uncertainty.

**Inputs:**
- `lower`, `upper`: finite tolerance limits, `lower` below `upper`.
- `expanded_uncertainty`: finite and greater than 0.

**Result:** `(upper - lower) / (2 U)`, with no unit.

**It fails when:** A limit is not finite, `lower` is not below `upper`, or `expanded_uncertainty` is not valid.

**Method:** The definition in common use; it was not read from a source.

**Example:**

```rust
use ricemath_gum::conformity::*;
let r = test_uncertainty_ratio(-2.0_f64, 2.0, 0.5)?; // 4.0
```

**Sources:** <!-- bib:start --> JCGM 106:2012, The role of measurement uncertainty in conformity assessment, missing (not read). Method: docs/methods/conformity.md#test_uncertainty_ratio. <!-- bib:end -->

### consumer_risk

**In plain words:** Gives the chance that an item is out of tolerance and still accepted.

**More detail:** This is a conformity-assessment function: a test laboratory uses it to say pass or fail against a tolerance and to state the risk. All values have the unit of the measurand; probabilities have no unit.

**How it fits:** [producer_risk](#producer_risk) is the other risk.

**Inputs:**
- `y0`, `u0`: the mean and standard deviation of the true values of the items (the prior). `u0` must be greater than 0.
- `lower`, `upper`: the tolerance limits.
- `a_lower`, `a_upper`: the acceptance limits, `a_lower` not above `a_upper`.
- `u_m`: the standard uncertainty of the measurement. It must be greater than 0.

**Result:** The probability, from 0 to 1.

**It fails when:** An input is not valid, or `u_m` is so small against `u0` that more than two million panels are needed.

**Method:** A 16-point Gauss-Legendre rule on panels of width `min(u0, u_m)` over the prior mean plus or minus 10 `u0`. The accuracy is 1e-12 absolute in `f64`. Derived; JCGM 106 was not read.

**Example:**

```rust
use ricemath_gum::conformity::*;
let r = consumer_risk(0.0_f64, 1.0, -2.0, 2.0, -2.0, 2.0, 0.5)?; // about 0.0124
```

### producer_risk

**In plain words:** Gives the chance that an item is in tolerance and still rejected.

**More detail:** This is a conformity-assessment function: a test laboratory uses it to say pass or fail against a tolerance and to state the risk. All values have the unit of the measurand; probabilities have no unit.

**How it fits:** [consumer_risk](#consumer_risk) is the other risk.

**Inputs:**
- The same as [consumer_risk](#consumer_risk).

**Result:** The probability, from 0 to 1.

**It fails when:** The same as [consumer_risk](#consumer_risk).

**Method:** The same integral method, over the tolerance interval, with the rejection probability.

**Example:**

```rust
use ricemath_gum::conformity::*;
let r = producer_risk(0.0_f64, 1.0, -2.0, 2.0, -2.0, 2.0, 0.5)?; // about 0.0405
```

## Laboratory comparisons

These functions are in the module `ricemath_gum::comparison`. The limits of the scores (1; 2 and 3) are the usual limits, not read from the standards.

### en_number

**In plain words:** Tells you how far a laboratory result is from a reference, in units of their combined expanded uncertainty.

**More detail:** A value from -1 to 1 is the usual pass limit. The formulas of the standards ISO 13528 and ISO/IEC 17043 were not read; this is the form in common use.

**How it fits:** It is in the module `ricemath_gum::comparison`. It is not in the other languages yet.

**Inputs:**
- `x`, `x_ref`: the result and the reference, in one unit. Finite.
- `expanded_u_x`, `expanded_u_ref`: their expanded uncertainties, in the same unit. Each must be finite and not negative.

**Result:** The En number, with no unit.

**It fails when:** an input is not finite, an uncertainty is negative, or both uncertainties are 0.

**Method:** It divides `x - x_ref` by the root of the sum of the squared expanded uncertainties.

**Example:**
```rust
use ricemath_gum::comparison::en_number;
let en = en_number(10.3_f64, 0.2, 10.0, 0.1).unwrap(); // 1.3416407864998738
```

**Sources:** <!-- bib:start --> Selection, Use and Interpretation of Proficiency Testing Schemes, 7.2.4 a) to d), pp. 16-17 (read directly). Method: docs/methods/comparison.md#en_number. <!-- bib:end -->

### zeta_score

**In plain words:** Tells you how far a result is from a reference, in units of their combined standard uncertainty.

**More detail:** The usual limits are 2 and 3. It is like the En number, with standard uncertainties.

**How it fits:** It is in the module `ricemath_gum::comparison`. It is not in the other languages yet.

**Inputs:**
- `x`, `x_ref`: the result and the reference, in one unit.
- `u_x`, `u_ref`: their standard uncertainties, in the same unit. Each must be finite and not negative.

**Result:** The zeta score, with no unit.

**It fails when:** an input is not finite, an uncertainty is negative, or both are 0.

**Method:** It divides `x - x_ref` by the root of the sum of the squared standard uncertainties.

**Example:**
```rust
use ricemath_gum::comparison::zeta_score;
let z = zeta_score(10.3_f64, 0.1, 10.0, 0.1).unwrap();
```

**Sources:** <!-- bib:start --> Selection, Use and Interpretation of Proficiency Testing Schemes, 7.2.4 a) to d), pp. 16-17 (read directly). Method: docs/methods/comparison.md#zeta_score. <!-- bib:end -->

### z_score

**In plain words:** Tells you how far a result is from the assigned value, in units of the standard deviation for proficiency assessment.

**More detail:** The usual limits are 2 and 3.

**How it fits:** It is in the module `ricemath_gum::comparison`. It is not in the other languages yet.

**Inputs:**
- `x`, `assigned`: the result and the assigned value, in one unit.
- `sigma_pt`: the standard deviation for proficiency assessment, in the same unit. It must be greater than 0.

**Result:** The z score, with no unit.

**It fails when:** an input is not finite or `sigma_pt` is not greater than 0.

**Method:** It divides `x - assigned` by `sigma_pt`.

**Example:**
```rust
use ricemath_gum::comparison::z_score;
let z = z_score(12.0_f64, 10.0, 0.5).unwrap(); // 4.0
```

**Sources:** <!-- bib:start --> Selection, Use and Interpretation of Proficiency Testing Schemes, 7.2.4 a) to d), pp. 16-17 (read directly). Method: docs/methods/comparison.md#z_score. <!-- bib:end -->

### z_prime_score

**In plain words:** Tells you how far a result is from the assigned value, when the assigned value has its own uncertainty.

**More detail:** It adds the standard uncertainty of the assigned value to `sigma_pt`, as squares.

**How it fits:** It is in the module `ricemath_gum::comparison`. It is not in the other languages yet.

**Inputs:**
- `x`, `assigned`: the result and the assigned value, in one unit.
- `sigma_pt`: greater than 0, in the same unit.
- `u_assigned`: the standard uncertainty of the assigned value. Each must be finite and not negative.

**Result:** The z' score, with no unit.

**It fails when:** an input is not finite, `sigma_pt` is not greater than 0, or `u_assigned` is negative.

**Method:** It divides `x - assigned` by the root of `sigma_pt^2 + u_assigned^2`.

**Example:**
```rust
use ricemath_gum::comparison::z_prime_score;
let z = z_prime_score(12.0_f64, 10.0, 0.3, 0.4).unwrap(); // 4.0
```

**Sources:** <!-- bib:start --> Selection, Use and Interpretation of Proficiency Testing Schemes, 7.2.4 a) to d), pp. 16-17 (read directly). Method: docs/methods/comparison.md#z_prime_score. <!-- bib:end -->

### score_class

**Withdrawn.** This function has no clear free source. Every call returns an error. See [WITHDRAWN.md](../WITHDRAWN.md).

**In plain words:** It was meant to tell you if a score is satisfactory, questionable or unsatisfactory. Compare the score with your own limits.

**How it fits:** It is in the module `ricemath_gum::comparison`. The type `ScoreClass` stays.

**Result:** An error: `Error::NoValue` with the reason "withdrawn: no clear free source, see docs/WITHDRAWN.md".

### degree_of_equivalence

**In plain words:** Tells you the difference between a result and a reference, with its uncertainty.

**More detail:** The uncertainty of the difference can use the covariance of the two values.

**How it fits:** It is in the module `ricemath_gum::comparison`. It is not in the other languages yet.

**Inputs:**
- `x`, `x_ref`: in one unit.
- `u_x`, `u_ref`: standard uncertainties. Each must be finite and not negative.
- `covariance`: in the square of that unit. Finite.

**Result:** The difference, its standard uncertainty and its expanded uncertainty (k = 2).

**It fails when:** an input is not finite, an uncertainty is negative, or the variance of the difference is negative.

**Method:** The variance is `u_x^2 + u_ref^2 - 2 covariance`.

**Example:**
```rust
use ricemath_gum::comparison::degree_of_equivalence;
let (d, u, big_u) = degree_of_equivalence(10.3_f64, 0.3, 10.0, 0.4, 0.0).unwrap();
```

**Sources:** <!-- bib:start --> Proposed guidelines for the evaluation of key comparison data, eq. 3 and 4 (read directly); JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement, 5.2.2, eq. (13), p. 21 (read directly). Method: docs/methods/comparison.md#degree_of_equivalence. <!-- bib:end -->

### pairwise_degree_of_equivalence

**In plain words:** Tells you the difference between two independent results, with its uncertainty.

**More detail:** It is `degree_of_equivalence` with covariance 0.

**How it fits:** It is in the module `ricemath_gum::comparison`. It is not in the other languages yet.

**Inputs:**
- `x_i`, `x_j`: in one unit.
- `u_i`, `u_j`: standard uncertainties. Each must be finite and not negative.

**Result:** The difference, its standard uncertainty and its expanded uncertainty (k = 2).

**It fails when:** an input is not finite or an uncertainty is negative.

**Method:** The variance is `u_i^2 + u_j^2`.

**Example:**
```rust
use ricemath_gum::comparison::pairwise_degree_of_equivalence;
let (d, u, big_u) = pairwise_degree_of_equivalence(1.0_f64, 0.3, 0.0, 0.4).unwrap();
```

**Sources:** <!-- bib:start --> Proposed guidelines for the evaluation of key comparison data, section 5, step 4(c)ii (read directly). Method: docs/methods/comparison.md#pairwise_degree_of_equivalence. <!-- bib:end -->

### degree_of_equivalence_to_weighted_mean

**In plain words:** Tells you how far result number `i` is from the weighted mean of all results.

**More detail:** The weighted mean uses the weights `1 / u^2`. The mean contains result `i`, so the variance of the difference is `u_i^2 - u_ref^2`. This was derived for this library.

**How it fits:** It is in the module `ricemath_gum::comparison`. It is not in the other languages yet.

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.
- `i`: the zero-based index of the result.

**Result:** The difference, its standard uncertainty and its expanded uncertainty (k = 2).

**It fails when:** a list is too short or has the wrong length, a value is not valid, or `i` is out of range.

**Method:** It computes the weighted mean and the difference of result `i` to it.

**Example:**
```rust
use ricemath_gum::comparison::degree_of_equivalence_to_weighted_mean;
let (d, u, big_u) = degree_of_equivalence_to_weighted_mean(&[10.0_f64, 12.0, 11.0], &[0.5; 3], 0).unwrap();
```

**Sources:** <!-- bib:start --> Proposed guidelines for the evaluation of key comparison data, eq. 1 to 5, Appendix C (read directly). Method: docs/methods/comparison.md#degree_of_equivalence_to_weighted_mean. <!-- bib:end -->

### consistency_chi_square

**In plain words:** Tells you if several results agree within their uncertainties.

**More detail:** A small probability says that the results differ more than their uncertainties allow.

**How it fits:** It is in the module `ricemath_gum::comparison`. It is not in the other languages yet.

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.

**Result:** The chi-square value, the degrees of freedom (n - 1) and the upper tail probability.

**It fails when:** a list is too short or has the wrong length, or a value is not valid.

**Method:** It sums the weighted squares of the differences to the weighted mean and sums the finite series of the chi-square tail.

**Example:**
```rust
use ricemath_gum::comparison::consistency_chi_square;
let (chi2, dof, p) = consistency_chi_square(&[10.0_f64, 12.0, 11.0], &[0.5; 3]).unwrap();
```

**Sources:** <!-- bib:start --> Proposed guidelines for the evaluation of key comparison data, section 5, step 3 (read directly). Method: docs/methods/comparison.md#consistency_chi_square. <!-- bib:end -->

### consensus_dersimonian_laird

**In plain words:** Gives a consensus value of several results that disagree, with a dark uncertainty that covers the disagreement.

**More detail:** The model is `x_j = mu + lambda_j + e_j` with `var(lambda_j) = tau^2`. The standard uncertainty of the mean does not include the uncertainty of the dark variance. It is too small for few laboratories (under about 6).

**How it fits:** It is in the module `ricemath_gum::comparison`. It is not in the other languages yet.

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.

**Result:** The mean, its standard uncertainty and the dark variance `tau2` (the square of the unit).

**It fails when:** a list is too short or has the wrong length, or a value is not valid.

**Method:** It estimates `tau2` by the moment equation `Q = (n - 1) + tau2 (S1 - S2 / S1)`, then takes the mean with the weights `1 / (u^2 + tau2)`.

**Example:**
```rust
use ricemath_gum::comparison::consensus_dersimonian_laird;
let (mean, u, tau2) = consensus_dersimonian_laird(&[10.0_f64, 12.0, 11.0], &[0.5; 3]).unwrap(); // 11, 0.577.., 0.75
```

**Sources:** <!-- bib:start --> arXiv:2109.12526 (title not recorded), eq. 1 and 2, p. 9 (read directly); Consensus Values and Weighting Factors, section 6, p. 381 (read directly); Meta-analysis in clinical trials, missing (not read). Method: docs/methods/comparison.md#consensus_dersimonian_laird. <!-- bib:end -->

### consensus_mandel_paule

**In plain words:** Gives a consensus value of several results that disagree, with a dark uncertainty found by the Mandel-Paule method.

**More detail:** It solves for the dark variance that makes the weighted chi-square equal to n - 1. The standard uncertainty of the mean does not include the uncertainty of the dark variance. It is too small for few laboratories (under about 6).

**How it fits:** It is in the module `ricemath_gum::comparison`. It is not in the other languages yet.

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.

**Result:** The mean, its standard uncertainty and the dark variance `tau2` (the square of the unit).

**It fails when:** a list is too short or has the wrong length, a value is not valid, or no bracket of the root is found.

**Method:** It brackets the root of `F(tau2) = sum (x_j - m)^2 / (u_j^2 + tau2) - (n - 1)` and bisects. It gives 0 when `F(0)` is not positive.

**Example:**
```rust
use ricemath_gum::comparison::consensus_mandel_paule;
let (mean, u, tau2) = consensus_mandel_paule(&[10.0_f64, 12.0, 11.0], &[0.5; 3]).unwrap(); // 11, 0.577.., 0.75
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

**Sources:** <!-- bib:start --> Consensus Values and Weighting Factors, eq. 1, 3, 5, 6 (read directly). Method: docs/methods/comparison.md#consensus_mandel_paule. <!-- bib:end -->

## Conformity and comparison functions in each language

These languages have the conformity and comparison functions now: Rust, Go, Ada, JavaScript (WebAssembly), the Excel add-in, the Excel XLL, COBOL, C, Python, Fortran, C#, Java, R, Perl, and MATLAB and Octave.
The C library has one export for each function, for `double` and for `float`: `rm_gum_<name>` and `rm_gum_<name>_f32`.
An absent tolerance limit is NaN in C, `None` in Python, `NA` or `NULL` in R, `null` in C# and Java.
Rules, score kinds and classes are integer codes in C and names in Python, R, C# and Java.
Ada does not have all of these functions yet. Its page says which ones. The Excel XLL (`GUM.<NAME>`) and COBOL have all 21; each takes the numbers of the C function in the same order.

Plain call, the same in every language that has the functions: the En number of the value 1 with expanded uncertainty 2 and the
reference value 0 with expanded uncertainty 2 is 0.35355339 (the difference 1 divided by the square root of 8).
An invalid input, for example a negative uncertainty, gives the error kind `invalid_input` and names the argument.
