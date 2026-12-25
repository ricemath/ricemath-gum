# ricemath-gum for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-gum/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-gum/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-gum/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-gum/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-gum/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#vb)


## What it does

Every measurement is a little wrong. A ruler, a scale or a sensor never gives the exact value.
This library tells you how wrong a result can be.
You give it the size of the small errors in each measured value and the rule that turns them into a result.
It gives back one number: how far the result can be from the true value.
For example, you measure a box that is 2 m long and 3 m wide, and each side is wrong by about 0.1 m.
The library tells you how wrong the area of 6 square metres can be.
It follows the GUM, the Guide to the Expression of Uncertainty in Measurement, and its Monte Carlo supplement.

The COBOL binding calls the C library of `ricemath-gum` with `CALL STATIC`. The copybook `cobol/copy/ricemath_gum.cpy` gives the status codes and the records of the C header.

## Install

You need GnuCOBOL 3 or later (`cobc`), a C compiler and Rust to build the C library.

```sh
git clone https://github.com/ricemath/ricemath-gum.git
cd ricemath-gum
cargo build --release --manifest-path capi/Cargo.toml
cobc -x -I cobol/copy -o example cobol/example/example.cob \
  target/release/libricemath_gum_capi.a -ldl -lpthread -lm
./example
```

To read numbers from text in your own program, compile `cobol/tools/helper.c` with `gcc -c` and add its object file to the `cobc` line.

## Example

```cobol
      *> Example: the 95 % coverage factor, the expanded uncertainty and an error.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "ricemath_gum.cpy".
       01  P                           COMP-2 VALUE 0.95.
       01  NU                          COMP-2 VALUE 10.
       01  UC                          COMP-2 VALUE 0.25.
       01  BAD                         COMP-2 VALUE 1.5.
       01  K                           COMP-2.
       01  U                           COMP-2.
       01  STATUS-CODE                 BINARY-LONG.
       01  KIND                        BINARY-LONG.
       01  K-EDIT                      PIC -9.9999.
       01  U-EDIT                      PIC -9.9999.
       01  FIELD-NAME                  PIC X(32).
       PROCEDURE DIVISION.
           CALL STATIC "rm_gum_coverage_factor" USING
               BY VALUE P NU BY REFERENCE K RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE K TO K-EDIT
           DISPLAY "coverage factor k = " K-EDIT
           CALL STATIC "rm_gum_expanded_uncertainty" USING
               BY VALUE UC P NU BY REFERENCE U RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           MOVE U TO U-EDIT
           DISPLAY "expanded uncertainty U = " U-EDIT
           CALL STATIC "rm_gum_coverage_factor" USING
               BY VALUE BAD NU BY REFERENCE K RM-GUM-ERROR-DETAIL
               RETURNING STATUS-CODE
           CALL STATIC "rm_gum_error_kind" USING BY VALUE STATUS-CODE
               RETURNING KIND
           UNSTRING RM-DETAIL-FIELD DELIMITED BY X"00" INTO FIELD-NAME
           DISPLAY "error kind " KIND " (invalid input) in argument "
               FUNCTION TRIM(FIELD-NAME)
           STOP RUN.
```

Output:

```text
coverage factor k =  2.2281
expanded uncertainty U =  0.5570
error kind +0000000001 (invalid input) in argument p
```

## How to read an error

Each function returns a status in `RETURNING STATUS-CODE`, a `BINARY-LONG`. The value 0 (`RM-GUM-OK`) means success.
A wrong input does not stop your program.

- `CALL STATIC "rm_gum_error_kind" USING BY VALUE STATUS-CODE RETURNING KIND` gives the kind: 1 `RM-GUM-INVALID-INPUT`, 2 `RM-GUM-NO-VALUE`, 3 `RM-GUM-NO-CONVERGENCE`, 4 `RM-GUM-NULL-POINTER`, 5 `RM-GUM-PANIC` or 6 `RM-GUM-UNKNOWN-ERROR`.
- The last argument is a `RM-GUM-ERROR-DETAIL` record. `RM-DETAIL-FIELD` has the name of the input that is wrong, ended by a zero byte, and `RM-DETAIL-REASON` has the reason. Set `RM-DETAIL-SET` to 0 before the call.

The example above shows an error.

## Functions

Each function is called as `rm_gum_` followed by the name below. Numbers are `COMP-2` (double precision). Pass a number `BY VALUE` and a list or an output `BY REFERENCE`.
An argument `out` receives the result. An argument that ends in `_len` is the number of values of the list before it, a `BINARY-DOUBLE UNSIGNED` passed `BY VALUE`.
The unit is yours: an uncertainty has the unit of its quantity.
A 32-bit form of each function has the name ending in `_f32`; the copybook explains how to pass a float.

### normal_cdf

```cobol
CALL STATIC "rm_gum_normal_cdf" USING
    BY VALUE Z
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Tells you how likely it is that a normal value is at or below a given number. The number is counted in standard deviations from the mean.

**Inputs:**
- `z`: the value, in standard deviations, with no unit. It can be any number, and it can be infinity. It cannot be NaN.

**Result:** The cumulative probability, from 0 to 1.

**It fails when:** `z` is NaN.

### normal_quantile

```cobol
CALL STATIC "rm_gum_normal_quantile" USING
    BY VALUE P
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Tells you which value has a given share of the normal values below it. It is the opposite of `normal_cdf`.

**Inputs:**
- `p`: the cumulative probability, with no unit. It must be finite and strictly between 0 and 1.

**Result:** The value, in standard deviations, with no unit.

**It fails when:** `p` is not finite, or is 0 or 1 or outside that range.

### student_t_cdf

```cobol
CALL STATIC "rm_gum_student_t_cdf" USING
    BY VALUE T NU
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Tells you how likely it is that a Student t value is at or below a given number. Use it when you have little data.

**Inputs:**
- `t`: the value, with no unit. It must not be NaN.
- `nu`: the degrees of freedom, with no unit. It must be finite and greater than 0. It can be a fraction.

**Result:** The cumulative probability, from 0 to 1.

**It fails when:** `t` is NaN, `nu` is not finite, `nu` is zero or negative, or the calculation does not converge.

### student_t_quantile

```cobol
CALL STATIC "rm_gum_student_t_quantile" USING
    BY VALUE P NU
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Tells you which Student t value has a given share of the values below it. It is the opposite of `student_t_cdf`.

**Inputs:**
- `p`: the cumulative probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be finite and greater than 0.

**Result:** The t value, with no unit.

**It fails when:** `p` is outside 0 to 1, `nu` is not finite or is not positive, or the calculation does not converge.

### coverage_factor

```cobol
CALL STATIC "rm_gum_coverage_factor" USING
    BY VALUE P NU
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. Use 0.95 for the usual range of 95 in 100.

**Inputs:**
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity selects the normal distribution.

**Result:** The coverage factor k, with no unit.

**It fails when:** `p` is outside 0 to 1 or is not finite, `nu` is NaN or is not positive, or the calculation does not converge.

### expanded_uncertainty

```cobol
CALL STATIC "rm_gum_expanded_uncertainty" USING
    BY VALUE U-C P NU
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Tells you the wide range around your result that holds the true value with the chance you want. It is the number that you report with a result.

**Inputs:**
- `u_c`: the combined standard uncertainty, in the unit of the result. It must be finite and not negative.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity is allowed.

**Result:** The expanded uncertainty, in the unit of the result.

**It fails when:** `u_c` is negative or not finite, `p` is outside 0 to 1, or `nu` is NaN or not positive.

### coverage_probability

```cobol
CALL STATIC "rm_gum_coverage_probability" USING
    BY VALUE K NU
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Tells you how likely it is that the true value is inside a range of a given width. It is the opposite of `coverage_factor`.

**Inputs:**
- `k`: the coverage factor, with no unit. It must not be negative. Infinity is allowed.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity is allowed.

**Result:** The coverage probability, from 0 to 1. A `k` of infinity gives 1.

**It fails when:** `k` is negative or NaN, or `nu` is NaN or not positive.

### type_b_degrees_of_freedom

```cobol
CALL STATIC "rm_gum_type_b_degrees_of_freedom" USING
    BY VALUE RELATIVE-UNCERTAINTY
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. You say how sure you are of that uncertainty.

**Inputs:**
- `relative_uncertainty`: how uncertain the uncertainty itself is, as a fraction with no unit. It must be finite and not negative. A value of 0.25 means 25 percent.

**Result:** The degrees of freedom, with no unit. A value of 0 gives infinity.

**It fails when:** the input is not finite or is negative, or the result is too large to store.

### combined_standard_uncertainty

```cobol
CALL STATIC "rm_gum_combined_standard_uncertainty" USING
    BY REFERENCE C
    BY VALUE C-LEN
    BY REFERENCE U
    BY VALUE U-LEN
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. Use it when the inputs are not linked to each other.

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite. The list must have at least one value.
- `u`: the standard uncertainties of the inputs, in the unit of each input. Each must be finite and not negative. The list must be as long as `c`.

**Result:** The combined standard uncertainty, in the unit of the result.

**It fails when:** an input is not finite (NaN or infinity), a standard uncertainty is negative, a list is empty, or the lists have different lengths.

### combined_standard_uncertainty_correlated

```cobol
CALL STATIC "rm_gum_combined_standard_uncertainty_correlated" USING
    BY REFERENCE C
    BY VALUE C-LEN
    BY REFERENCE U
    BY VALUE U-LEN
    BY REFERENCE R
    BY VALUE R-LEN
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Tells you how uncertain a result is when some inputs are linked to each other. You give the strength of each link as a correlation number.

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative.
- `r`: the correlation matrix, with no unit, as a flat list row by row. It must hold n times n values. Each value is from -1 to 1, the matrix is symmetric, and the diagonal is 1.

**Result:** The combined standard uncertainty, in the unit of the result.

**It fails when:** an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is not 1, a value is outside -1 to 1, or the matrix gives a negative variance.

### combined_standard_uncertainty_covariance

```cobol
CALL STATIC "rm_gum_combined_standard_uncertainty_covariance" USING
    BY REFERENCE C
    BY VALUE C-LEN
    BY REFERENCE V
    BY VALUE V-LEN
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Tells you how uncertain a result is when you know the covariance table of the inputs. Use it when you have covariances and not correlations.

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `v`: the covariance matrix as a flat list row by row, in the product of the units of the two inputs. It must hold n times n values. It is symmetric, and the diagonal values are not negative.

**Result:** The combined standard uncertainty, in the unit of the result.

**It fails when:** an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is negative, or the matrix gives a negative variance.

### effective_degrees_of_freedom

```cobol
CALL STATIC "rm_gum_effective_degrees_of_freedom" USING
    BY REFERENCE C
    BY VALUE C-LEN
    BY REFERENCE U
    BY VALUE U-LEN
    BY REFERENCE NU
    BY VALUE NU-LEN
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Tells you how much data supports the final uncertainty. You need it to choose the right coverage factor when some inputs come from few measurements.

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative.
- `nu`: the degrees of freedom of each input, with no unit. Each must be greater than 0. Infinity is allowed.

**Result:** The effective degrees of freedom, with no unit. It can be infinity.

**It fails when:** an input is not finite (except infinity in `nu`), a standard uncertainty is negative, a degrees-of-freedom value is zero or negative, a list is empty or has the wrong length, or all contributions are zero.

### uniform_open

```cobol
CALL STATIC "rm_gum_uniform_open" USING
    BY VALUE BITS
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Turns random bits into a random number between 0 and 1. The number is never exactly 0 and never exactly 1.

**Inputs:**
- `bits`: 64 random bits as an unsigned integer. Any value is allowed.

**Result:** A number strictly between 0 and 1, with no unit.

**It fails when:** it never fails.

### mc_summary

```cobol
CALL STATIC "rm_gum_mc_summary" USING
    BY REFERENCE VALUES
    BY VALUE VALUES-LEN P
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. Use it when you ran the trials yourself.

**Inputs:**
- `values`: the model values of all trials, in the unit of the result. Each must be finite. The function sorts the list in place. You need enough values for the chosen `p`.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.

**Result:** The mean, the standard uncertainty, and the ends of the symmetric range and of the shortest range.

**It fails when:** a value is not finite, `p` is outside 0 to 1, or the list is too short for `p`. `out` is a `RM-GUM-MC-SUMMARY-VALUES`.

### sensitivity_coefficients

```cobol
CALL STATIC "rm_gum_sensitivity_coefficients" USING
    BY VALUE MODEL MODEL-CTX
    BY REFERENCE X
    BY VALUE X-LEN
    BY REFERENCE C
    BY VALUE C-LEN
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Tells you how much the result changes when you change one input a little. It does this for every input, and it also gives you the result itself. You write the model one time and the library does the rest.

**Inputs:**
- `model`: your model, a C function, whose address you pass as a `USAGE FUNCTION-POINTER` or `POINTER`, with the arguments `x`, `n` (`BINARY-DOUBLE UNSIGNED`, by value), `ctx` (by value) and `d`. The list `x` holds 2 numbers for each input: its value and its rate of change. Return the model value and put the rate of change of the result in `d(1)`.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `c`: an output list, as long as `x`. The function writes the coefficients here.
- `model_ctx`: a `POINTER` that the library passes to your model. Use a `POINTER` set to `NULL` when the model needs no data.

**Result:** The value of the model at `x`, in the unit of the result. The function also fills `c`.

**It fails when:** an input is not finite, `x` is empty, a buffer has the wrong length, or the model gives a value that is not finite. A model can have at most 64 inputs.

### coverage_factor_trapezoidal

```cobol
CALL STATIC "rm_gum_coverage_factor_trapezoidal" USING
    BY VALUE P BETA
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Gives the coverage factor for an input that follows a symmetric trapezoid distribution. Use it when the limits of the input are known but its shape is not a bell.

**Inputs:**
- `p`: the coverage probability, with no unit. It must be greater than 0 and less than 1.
- `beta`: the ratio of the flat top to the full base, with no unit. It must be from 0 to 1.

**Result:** The coverage factor, with no unit.

### coverage_probability_trapezoidal

```cobol
CALL STATIC "rm_gum_coverage_probability_trapezoidal" USING
    BY VALUE K BETA
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Tells you how likely a value of a symmetric trapezoid distribution is to fall within a given number of standard deviations of the centre.

**Inputs:**
- `k`: the coverage factor, with no unit. It must be finite and not negative.
- `beta`: the ratio of the flat top to the full base, with no unit. It must be from 0 to 1.

**Result:** The coverage probability, with no unit, from 0 to 1.

### coverage_factor_arcsine

```cobol
CALL STATIC "rm_gum_coverage_factor_arcsine" USING
    BY VALUE P
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Gives the coverage factor for an input that follows an arcsine (U-shaped) distribution, for example a value that swings between two limits.

**Inputs:**
- `p`: the coverage probability, with no unit. It must be greater than 0 and less than 1.

**Result:** The coverage factor, with no unit.

### type_b_rectangular

```cobol
CALL STATIC "rm_gum_type_b_rectangular" USING
    BY VALUE HALF-WIDTH
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Turns the limits of a value into a standard uncertainty when every value between the limits is equally likely.

**Inputs:**
- `half_width`: the distance from the centre to a limit, in the unit of the quantity. It must be finite and not negative.

**Result:** The standard uncertainty, in the unit of the half-width.

### type_b_triangular

```cobol
CALL STATIC "rm_gum_type_b_triangular" USING
    BY VALUE HALF-WIDTH
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Turns the limits of a value into a standard uncertainty when values near the centre are more likely than values near the limits.

**Inputs:**
- `half_width`: the distance from the centre to a limit, in the unit of the quantity. It must be finite and not negative.

**Result:** The standard uncertainty, in the unit of the half-width.

### type_b_arcsine

```cobol
CALL STATIC "rm_gum_type_b_arcsine" USING
    BY VALUE HALF-WIDTH
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Turns the limits of a value into a standard uncertainty when the value swings between the limits and is most often near them.

**Inputs:**
- `half_width`: the distance from the centre to a limit, in the unit of the quantity. It must be finite and not negative.

**Result:** The standard uncertainty, in the unit of the half-width.

### type_b_trapezoidal

```cobol
CALL STATIC "rm_gum_type_b_trapezoidal" USING
    BY VALUE HALF-WIDTH BETA
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Turns the limits of a value into a standard uncertainty when the distribution is a trapezoid: flat in the middle and sloped at the ends.

**Inputs:**
- `half_width`: the distance from the centre to a limit, in the unit of the quantity. It must be finite and not negative.
- `beta`: the ratio of the flat half-width to the full half-width, with no unit. It must be from 0 to 1.

**Result:** The standard uncertainty, in the unit of the half-width.

### type_b_curvilinear_trapezoidal

```cobol
CALL STATIC "rm_gum_type_b_curvilinear_trapezoidal" USING
    BY VALUE HALF-WIDTH D
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Turns the limits of a value into a standard uncertainty when the limits themselves are not exact, as for a volume that depends on temperature.

**Inputs:**
- `half_width`: the half-width of the outer limits, in the unit of the quantity. It must be finite and not negative.
- `d`: how much the limits can move, in the same unit. It must be from 0 to the half-width.

**Result:** The standard uncertainty, in the unit of the half-width.

### relative_uncertainty_power_model

```cobol
CALL STATIC "rm_gum_relative_uncertainty_power_model" USING
    BY REFERENCE P
    BY VALUE P-LEN
    BY REFERENCE X
    BY VALUE X-LEN
    BY REFERENCE U
    BY VALUE U-LEN
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Gives the relative uncertainty of a result that is a product of inputs, each raised to a power. Use it for rules such as area = length times width.

**Inputs:**
- `p`: the exponent of each input, with no unit. Each must be finite.
- `x`: the values of the inputs, in their own units. Each must be finite and not zero.
- `u`: the standard uncertainties of the inputs, in the unit of each input. Each must be finite and not negative.

**Result:** The relative uncertainty of the result, with no unit.

### type_a_covariance_of_means

```cobol
CALL STATIC "rm_gum_type_a_covariance_of_means" USING
    BY REFERENCE X
    BY VALUE X-LEN
    BY REFERENCE Y
    BY VALUE Y-LEN
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Tells you how the means of two series of paired observations vary together.

**Inputs:**
- `x`: the first series of observations, in their own unit. Each must be finite. You need at least 2.
- `y`: the second series, in its own unit. It must have as many values as `x`.

**Result:** The covariance of the two means, in the product of the two units.

### type_a_correlation

```cobol
CALL STATIC "rm_gum_type_a_correlation" USING
    BY REFERENCE X
    BY VALUE X-LEN
    BY REFERENCE Y
    BY VALUE Y-LEN
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Tells you how strongly two series of paired observations are linked, as a number from -1 to 1.

**Inputs:**
- `x`: the first series of observations, in their own unit. Each must be finite. You need at least 2.
- `y`: the second series, in its own unit. It must have as many values as `x`.

**Result:** The correlation, with no unit, from -1 to 1.

### coverage_region_probability

```cobol
CALL STATIC "rm_gum_coverage_region_probability" USING
    BY VALUE K M
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Tells you how likely the true values of several outputs are to be inside a round region around the estimate, when the outputs follow a normal distribution.

**Inputs:**
- `k`: the radius of the region, in standard deviations, with no unit. It must be finite and not negative.
- `m`: the number of outputs, with no unit. It must be 1 or more.

**Result:** The probability, with no unit, from 0 to 1.

### coverage_region_factor

```cobol
CALL STATIC "rm_gum_coverage_region_factor" USING
    BY VALUE P M
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Gives the radius of the round region that holds a chosen share of the likely values of several outputs.

**Inputs:**
- `p`: the coverage probability, with no unit. It must be greater than 0 and less than 1.
- `m`: the number of outputs, with no unit. It must be 1 or more.

**Result:** The radius `k`, in standard deviations, with no unit.

### uncertainty_contributions

```cobol
CALL STATIC "rm_gum_uncertainty_contributions" USING
    BY REFERENCE C
    BY VALUE C-LEN
    BY REFERENCE U
    BY VALUE U-LEN
    BY REFERENCE CONTRIBUTIONS
    BY VALUE CONTRIBUTIONS-LEN
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Tells you how much each input adds to the combined uncertainty, in the unit of the result.

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `u`: the standard uncertainties of the inputs, in the unit of each input. Each must be finite and not negative.
- `out`: the buffer for the answer. Unit: none. It must be as long as `c`.

**Result:** The combined standard uncertainty, in the unit of the result. It also writes the absolute contribution of each input into `out`.

### contribution_shares

```cobol
CALL STATIC "rm_gum_contribution_shares" USING
    BY REFERENCE C
    BY VALUE C-LEN
    BY REFERENCE U
    BY VALUE U-LEN
    BY REFERENCE CONTRIBUTIONS
    BY VALUE CONTRIBUTIONS-LEN
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Tells you what share of the total variance each input causes, so you can see which input to improve first.

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `u`: the standard uncertainties of the inputs, in the unit of each input. Each must be finite and not negative.
- `out`: the buffer for the answer. Unit: none. It must be as long as `c`.

**Result:** The combined standard uncertainty, in the unit of the result. It also writes the share of each input into `out`, with no unit. The shares add up to 1.

### output_covariance

```cobol
CALL STATIC "rm_gum_output_covariance" USING
    BY REFERENCE C
    BY VALUE C-LEN M
    BY REFERENCE V
    BY VALUE V-LEN
    BY REFERENCE COVARIANCE
    BY VALUE COVARIANCE-LEN
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Tells you how several results vary together, when you know how each result changes with each input and how the inputs vary together.

**Inputs:**
- `c`: the sensitivity matrix: `m` rows, one row for each result, in the unit of the result per unit of each input. Each value must be finite.
- `m`: the number of results, with no unit. It must be 1 or more.
- `v`: the covariance matrix of the inputs, in the product of the input units. It must be square and symmetric.
- `out`: the buffer for the answer. Unit: none. It must hold `m*m` values.

**Result:** No value. It writes the output covariance matrix into `out`, row by row, in the product of the result units.

### output_correlation

```cobol
CALL STATIC "rm_gum_output_correlation" USING
    BY REFERENCE U-Y
    BY VALUE U-Y-LEN M
    BY REFERENCE CORRELATION
    BY VALUE CORRELATION-LEN
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Turns a covariance matrix of results into a correlation matrix, so you can see how strongly the results are linked.

**Inputs:**
- `u_y`: the covariance matrix of the results, in the product of the result units. It must be square, with `m*m` values and no negative diagonal value.
- `m`: the number of results, with no unit. It must be 1 or more.
- `out`: the buffer for the answer. Unit: none. It must hold `m*m` values.

**Result:** No value. It writes the correlation matrix into `out`, with no unit. Each value is between -1 and 1.

### type_a_evaluation

```cobol
CALL STATIC "rm_gum_type_a_evaluation" USING
    BY REFERENCE VALUES
    BY VALUE VALUES-LEN
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Finds the best value and its uncertainty from repeated measurements of the same thing.

**Inputs:**
- `values`: the repeated observations, in their own unit. Each must be finite. You need at least 2.

**Result:** A record with the mean, the sample standard deviation, the standard uncertainty of the mean (the deviation divided by the square root of n) and the degrees of freedom (n - 1, with no unit).

### gum_validation

```cobol
CALL STATIC "rm_gum_gum_validation" USING
    BY VALUE Y U-EXPANDED LOW HIGH U-MC SIGNIFICANT-DIGITS
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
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

```cobol
CALL STATIC "rm_gum_mc_multivariate_summary" USING
    BY REFERENCE VALUES
    BY VALUE VALUES-LEN M
    BY REFERENCE ESTIMATE
    BY VALUE ESTIMATE-LEN
    BY REFERENCE COVARIANCE
    BY VALUE COVARIANCE-LEN
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
```

**In plain words:** Finds the mean and the covariance of several outputs from the trials of a Monte Carlo run.

**Inputs:**
- `values`: the trials, row by row: each row holds the `m` outputs of one trial. Unit: none. Each must be finite.
- `m`: the number of outputs, with no unit. It must be 1 or more.
- `estimate`: the buffer for the means. Unit: none. It must hold `m` values.
- `covariance`: the buffer for the covariance matrix. Unit: none. It must hold `m*m` values.

**Result:** No value. It writes the means into `estimate` and the sample covariance matrix into `covariance`, in the units of the outputs.

### mc_coverage_region_factor

```cobol
CALL STATIC "rm_gum_mc_coverage_region_factor" USING
    BY REFERENCE VALUES
    BY VALUE VALUES-LEN M
    BY REFERENCE ESTIMATE
    BY VALUE ESTIMATE-LEN
    BY REFERENCE COVARIANCE
    BY VALUE COVARIANCE-LEN P
    BY REFERENCE WORK
    BY VALUE WORK-LEN
    BY REFERENCE OUT RM-GUM-ERROR-DETAIL
    RETURNING STATUS-CODE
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

Not in this language: `mixed_derivatives`, `second_order_standard_uncertainty`, `uncertainty_budget`, `sample`, `monte_carlo_fixed`, `monte_carlo_adaptive`, `conformity_probability`, `nonconformance_probability`, `acceptance_limits`, `guard_band_simple`, `acceptance_limits_guarded`, `decision`, `measurement_capability_index`, `test_uncertainty_ratio`, `consumer_risk`, `producer_risk`, `en_number`, `zeta_score`, `z_score`, `z_prime_score`, `score_class`, `degree_of_equivalence`, `pairwise_degree_of_equivalence`, `degree_of_equivalence_to_weighted_mean`, `consistency_chi_square`, `consensus_dersimonian_laird`, `consensus_mandel_paule`.

These functions take a model or a random source as a callback. The model must be a C function, and a COBOL paragraph cannot be one without a C helper. The helper `cobol/tools/helper.c` has such models for `sensitivity_coefficients` only. Use the C page or another language page for these functions.

## Release notes

- **Unreleased, in the repository:** COBOL binding with a test of every function that it offers, run in the gate.

## Source

The source folder is [cobol](https://github.com/ricemath/ricemath-gum/tree/main/cobol). Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-gum/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Conformity and comparison

COBOL does not have the conformity and comparison functions yet. It also lacks some other functions. The C library has them. The line below names each one.
Use the C library, Python, R, C#, Java or Fortran for these functions now.

Not in this language: `mixed_derivatives`, `second_order_standard_uncertainty`, `uncertainty_budget`, `sample`, `monte_carlo_fixed`, `monte_carlo_adaptive`, `conformity_probability`, `nonconformance_probability`, `acceptance_limits`, `guard_band_simple`, `acceptance_limits_guarded`, `decision`, `measurement_capability_index`, `test_uncertainty_ratio`, `consumer_risk`, `producer_risk`, `en_number`, `zeta_score`, `z_score`, `z_prime_score`, `score_class`, `degree_of_equivalence`, `pairwise_degree_of_equivalence`, `degree_of_equivalence_to_weighted_mean`, `consistency_chi_square`, `consensus_dersimonian_laird`, `consensus_mandel_paule`.
