**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-gum/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-gum/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-gum/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-gum/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-gum/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#vb)

# Ada library

`ada/` is a native Ada 2022 port of every public function of the Rust crate. It has no C code and no other library. Alire crate name in `ada/alire.toml`: `ricemath_gum`. The crate is not in the Alire index yet. Every package that does numerical work is generic: you choose `Ricemath_Gum.Single` (`Float`) or `Ricemath_Gum.Double` (`Long_Float`).

## Install

The package is not on the Alire index yet. Until then, build it from the source. Use a copy of this repository:

```sh
git clone https://github.com/ricemath/ricemath-gum
```

To use it from an Alire project, run this command in the folder of your project. Replace `<path of the copy>` with the path of the copy:

```sh
alr with ricemath_gum --use=<path of the copy>/ada
```

The command `alr with ricemath_gum` alone does not work today, because no crate with this name is in the index.

To build the library alone:

```sh
cd ricemath-gum/ada
alr build
```

Without Alire, add `ada/ricemath_gum.gpr` to your project with `with "ricemath_gum.gpr";`. The library needs a GNAT with Ada 2022 support.

## Use

Each function is in a package such as `Ricemath_Gum.Combine`. Make an instance for your real type. Then call the function:

```ada
package N renames Ricemath_Gum.Double;
package Combine is new Ricemath_Gum.Combine (N);
```

A function that can fail returns `N.Real_Result`. Test `Item.Failure.Kind` (`Success`, `Invalid_Input`, `No_Value` or `No_Convergence`), or read `Item.Value`. `Ricemath_Gum.Text (Item.Failure)` gives the same text as the Rust `Display`. Procedures return a status in an `out` parameter in the same way. The checks run in the order that each section gives.

Units: a result has the unit of the quantity that the section names. Probabilities are numbers from 0 to 1 and have no unit.

## Functions

The Ada library does not have these functions of the C library yet: the conformity functions, the comparison functions and `coverage_region_factor`. The C helpers `error_kind`, `error_kind_name` and `version` are not in Ada: the kind of an error is the type `Status_Kind`, and the version is in `alire.toml`.

### Uncertainty_Budget

**In plain words:** Does the whole job in one call. It finds the result, its uncertainty and the range to report. Use it when you want one answer and not each step.

Package: `Ricemath_Gum.Budget`.

Call:

```ada
procedure Uncertainty_Budget
   (Model       :
      not null access function (X : D.Dual_Array) return N.Dual;
```

Parameters, units, limits, result and errors:

> y = f (x); c_i = dy/dx_i; u_c from c and u (R, when Has_R, is the
> row-major correlation matrix and Nu must be all infinite);
> nu_eff by Welch-Satterthwaite; k = coverage factor (P, nu_eff);
> U = k u_c. Units: y, u_c and U of the model output, X and U_In of
> the inputs, Nu and P without unit. Errors in order: the errors of
> Sensitivity_Coefficients, then Invalid_Input "u", "nu", "p" (not
> finite or outside (0, 1)), "nu" (correlated inputs with finite nu),
> then the errors of the combine, welch and coverage functions;
> No_Value for a nonfinite U.

Example:

```ada
package Budget is new Ricemath_Gum.Budget (N);
--  Call Budget.Uncertainty_Budget with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Uncertainty_Contributions

**In plain words:** Part of the Ada library. The comment below tells you what it does.

Package: `Ricemath_Gum.Budget`.

Call:

```ada
function Uncertainty_Contributions
   (C, U : N.Real_Array;
```

Parameters, units, limits, result and errors:

> out_i = |c_i| u_i, in output units; returns u_c. Errors: Invalid_Input
> "c" (empty, nonfinite), "u" (wrong length, nonfinite, negative),
> "out" (wrong length); the errors of Combined_Standard_Uncertainty.

Example:

```ada
package Budget is new Ricemath_Gum.Budget (N);
--  Call Budget.Uncertainty_Contributions with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Contribution_Shares

**In plain words:** Part of the Ada library. The comment below tells you what it does.

Package: `Ricemath_Gum.Budget`.

Call:

```ada
function Contribution_Shares
   (C, U : N.Real_Array;
```

Parameters, units, limits, result and errors:

> out_i = (c_i u_i)^2 / sum (c_j u_j)^2, no unit; returns u_c.
> Errors: as Uncertainty_Contributions; No_Value for u_c = 0.

Example:

```ada
package Budget is new Ricemath_Gum.Budget (N);
--  Call Budget.Contribution_Shares with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Relative_Uncertainty_Power_Model

**In plain words:** Part of the Ada library. The comment below tells you what it does.

Package: `Ricemath_Gum.Budget`.

Call:

```ada
function Relative_Uncertainty_Power_Model
   (P, X, U : N.Real_Array) return N.Real_Result;
```

Parameters, units, limits, result and errors:

> u_rel = sqrt (sum (p_i u_i / x_i)^2), no unit, for a product of
> powers x_i^p_i. Errors: Invalid_Input "p", "x" (wrong length,
> nonfinite, zero), "u"; No_Value for a nonfinite term.

Example:

```ada
package Budget is new Ricemath_Gum.Budget (N);
--  Call Budget.Relative_Uncertainty_Power_Model with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Combined_Standard_Uncertainty

**In plain words:** Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. Use it when the inputs are not linked to each other.

Package: `Ricemath_Gum.Combine`.

Call:

```ada
function Combined_Standard_Uncertainty
   (C, U : N.Real_Array) return N.Real_Result;
```

Parameters, units, limits, result and errors:

> Matrices are row-major. C has output/input units; U has input units.
> u_c = sqrt (sum_i (c_i u_i)^2), in output units.
> Errors: Invalid_Input "c" (empty, nonfinite), "u" (wrong length,
> nonfinite or negative); No_Value for nonfinite terms or result.

Example:

```ada
package Combine is new Ricemath_Gum.Combine (N);
--  Call Combine.Combined_Standard_Uncertainty with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Combined_Standard_Uncertainty_Correlated

**In plain words:** Tells you how uncertain a result is when some inputs are linked to each other. You give the strength of each link as a correlation number.

Package: `Ricemath_Gum.Combine`.

Call:

```ada
function Combined_Standard_Uncertainty_Correlated
   (C, U, R : N.Real_Array) return N.Real_Result;
```

Parameters, units, limits, result and errors:

> u_c^2 = sum_ij c_i c_j u_i u_j r_ij, in output units squared.
> R is dimensionless. Errors: as above, plus Invalid_Input "r"
> (wrong shape, nonfinite, outside [-1,1], diagonal not 1, asymmetric);
> No_Value for negative variance beyond rounding tolerance.

Example:

```ada
package Combine is new Ricemath_Gum.Combine (N);
--  Call Combine.Combined_Standard_Uncertainty_Correlated with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Combined_Standard_Uncertainty_Covariance

**In plain words:** Tells you how uncertain a result is when you know the covariance table of the inputs. Use it when you have covariances and not correlations.

Package: `Ricemath_Gum.Combine`.

Call:

```ada
function Combined_Standard_Uncertainty_Covariance
   (C, V : N.Real_Array) return N.Real_Result;
```

Parameters, units, limits, result and errors:

> u_c^2 = sum_ij c_i c_j v_ij, in output units squared.
> V has input(i)*input(j) units. Errors: Invalid_Input "c", "v"
> (wrong shape, nonfinite, negative diagonal, asymmetric);
> No_Value for negative variance or a nonfinite result.

Example:

```ada
package Combine is new Ricemath_Gum.Combine (N);
--  Call Combine.Combined_Standard_Uncertainty_Covariance with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Output_Covariance

**In plain words:** Part of the Ada library. The comment below tells you what it does.

Package: `Ricemath_Gum.Combine`.

Call:

```ada
procedure Output_Covariance
   (C       : N.Real_Array;
```

Parameters, units, limits, result and errors:

> Output_ij = sum_pq C_ip V_pq C_jq, in output(i)*output(j) units.
> C is M by n; V is n by n in input(p)*input(q) units.
> Failure: Success, Invalid_Input "m", "c", "v", "out", or
> No_Value for negative variance or a nonfinite entry.

Example:

```ada
package Combine is new Ricemath_Gum.Combine (N);
--  Call Combine.Output_Covariance with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Output_Correlation

**In plain words:** Part of the Ada library. The comment below tells you what it does.

Package: `Ricemath_Gum.Combine`.

Call:

```ada
procedure Output_Correlation
   (U_Y     : N.Real_Array;
```

Parameters, units, limits, result and errors:

> Output_ij = U_Y_ij / sqrt (U_Y_ii U_Y_jj); diagonal 1; no unit.
> U_Y and Output are M by M. Failure: Success, Invalid_Input "m",
> "u_y", "out", or No_Value for nonpositive variance/nonfinite entry.

Example:

```ada
package Combine is new Ricemath_Gum.Combine (N);
--  Call Combine.Output_Correlation with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Coverage_Factor

**In plain words:** Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. Use 0.95 for the usual range of 95 in 100.

Package: `Ricemath_Gum.Coverage`.

Call:

```ada
function Coverage_Factor (P, Nu : N.Real) return N.Real_Result;
```

Parameters, units, limits, result and errors:

> k = -t_q(nu) with q = (1 - p)/2, dimensionless; nu = +inf uses the
> normal quantile. Errors in order: Invalid_Input "p" (not finite or
> not in (0,1)), "nu" (NaN or not positive); then the errors of the
> quantile; No_Value if the result is not finite.

Example:

```ada
package Coverage is new Ricemath_Gum.Coverage (N);
--  Call Coverage.Coverage_Factor with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Expanded_Uncertainty

**In plain words:** Tells you the wide range around your result that holds the true value with the chance you want. It is the number that you report with a result.

Package: `Ricemath_Gum.Coverage`.

Call:

```ada
function Expanded_Uncertainty
   (U_C, P, Nu : N.Real) return N.Real_Result;
```

Parameters, units, limits, result and errors:

> U = k u_c, in the units of u_c. Errors in order: Invalid_Input
> "u_c" (not finite or negative); the errors of Coverage_Factor;
> No_Value if the result is not finite.

Example:

```ada
package Coverage is new Ricemath_Gum.Coverage (N);
--  Call Coverage.Expanded_Uncertainty with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Coverage_Probability

**In plain words:** Tells you how likely it is that the true value is inside a range of a given width. It is the opposite of `coverage_factor`.

Package: `Ricemath_Gum.Coverage`.

Call:

```ada
function Coverage_Probability (K, Nu : N.Real) return N.Real_Result;
```

Parameters, units, limits, result and errors:

> p = 1 - 2 F(-k), dimensionless; nu = +inf uses the normal cdf.
> Errors in order: Invalid_Input "k" (NaN or negative), "nu" (NaN or
> not positive); the errors of the cdf, where "t" or "z" is named
> "k"; No_Value if the result is not finite.

Example:

```ada
package Coverage is new Ricemath_Gum.Coverage (N);
--  Call Coverage.Coverage_Probability with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Coverage_Factor_Trapezoidal

**In plain words:** Part of the Ada library. The comment below tells you what it does.

Package: `Ricemath_Gum.Coverage`.

Call:

```ada
function Coverage_Factor_Trapezoidal
   (P, Beta : N.Real) return N.Real_Result;
```

Parameters, units, limits, result and errors:

> k for the trapezoidal distribution with ratio beta in 0 .. 1,
> dimensionless, in units of the standard deviation.
> Errors in order: Invalid_Input "p", "beta".

Example:

```ada
package Coverage is new Ricemath_Gum.Coverage (N);
--  Call Coverage.Coverage_Factor_Trapezoidal with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Coverage_Region_Probability

**In plain words:** Tells you how likely it is that a result with several outputs is inside the region of a given factor `k`. It is the opposite of the region factor.

Package: `Ricemath_Gum.Coverage`.

Call:

```ada
function Coverage_Region_Probability
  (K : N.Real; M : Natural) return N.Real_Result;
```

Parameters, units, limits, result and errors:

> P(chi2_m <= k^2): a normal m-output vector lies in the region of
> factor k, dimensionless; k = +inf gives 1, k = 0 gives 0.
> Errors in order: Invalid_Input "k" (NaN or negative), "m" (not in
> 1 .. 100); No_Value if the result is not finite.

Example:

```ada
package Coverage is new Ricemath_Gum.Coverage (N);
--  Call Coverage.Coverage_Region_Probability with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Coverage_Probability_Trapezoidal

**In plain words:** Part of the Ada library. The comment below tells you what it does.

Package: `Ricemath_Gum.Coverage`.

Call:

```ada
function Coverage_Probability_Trapezoidal
   (K, Beta : N.Real) return N.Real_Result;
```

Parameters, units, limits, result and errors:

> p for k and beta. Errors in order: Invalid_Input "k" (NaN or
> negative), "beta" (not finite or outside 0 .. 1).

Example:

```ada
package Coverage is new Ricemath_Gum.Coverage (N);
--  Call Coverage.Coverage_Probability_Trapezoidal with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Coverage_Factor_Arcsine

**In plain words:** Part of the Ada library. The comment below tells you what it does.

Package: `Ricemath_Gum.Coverage`.

Call:

```ada
function Coverage_Factor_Arcsine (P : N.Real) return N.Real_Result;
```

Parameters, units, limits, result and errors:

> k = sqrt 2 sin (p pi/2) for the arcsine distribution.
> Errors: Invalid_Input "p" (not finite or not in (0,1)).

Example:

```ada
package Coverage is new Ricemath_Gum.Coverage (N);
--  Call Coverage.Coverage_Factor_Arcsine with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Sensitivity_Coefficients

**In plain words:** Tells you how much the result changes when you change one input a little. It does this for every input, and it also gives you the result itself. You write the model one time and the library does the rest.

Package: `Ricemath_Gum.Dual_Numbers`.

Call:

```ada
function Sensitivity_Coefficients
   (Model : not null access function (X : Dual_Array) return Dual;
```

Parameters, units, limits, result and errors:

> Seed each input once; c_i=dy/dx_i, output/input units; return y.
> Errors in order: Invalid_Input x (empty/nonfinite), work, c
> (wrong lengths); No_Value for a nonfinite value or coefficient.

Example:

```ada
package Dual_Numbers is new Ricemath_Gum.Dual_Numbers (N);
--  Call Dual_Numbers.Sensitivity_Coefficients with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Mixed_Derivatives

**In plain words:** Tells you how the result changes when you change two inputs together. You need it when the first-order sensitivities are not enough.

Package: `Ricemath_Gum.Jets`.

Call:

```ada
function Mixed_Derivatives
   (Model : not null access function (X : Jet_Array) return Jet;
```

Parameters, units, limits, result and errors:

> Evaluate the model once with jets: s on input i, t on input j.
> Each field has the output unit over the units of its inputs.
> Errors in order: Invalid_Input x (empty/nonfinite), i, j, work
> (wrong length); No_Value for a nonfinite field.

Example:

```ada
package Jets is new Ricemath_Gum.Jets (N);
--  Call Jets.Mixed_Derivatives with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Monte_Carlo_Fixed

**In plain words:** Finds the uncertainty of a result by trying a fixed number of random inputs. Use it when the simple method does not fit your model.

Package: `Ricemath_Gum.Monte_Carlo`.

Call:

```ada
procedure Monte_Carlo_Fixed
   (Model   : not null access function (X : N.Real_Array) return N.Real;
```

Parameters, units, limits, result and errors:

> One trial draws each input, then y = model (x). Values receives one
> y for each trial; the summary is Mc_Summary (Values, P), in the unit
> of y. P has no unit. Errors in order: Invalid_Input "inputs" (empty),
> "x" (length differs from Inputs), "p" (not finite or outside (0, 1));
> the errors of Sample; No_Value for a nonfinite y; the errors of
> Mc_Summary.

Example:

```ada
package Monte_Carlo is new Ricemath_Gum.Monte_Carlo (N);
--  Call Monte_Carlo.Monte_Carlo_Fixed with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Monte_Carlo_Fixed_Correlated

**In plain words:** Part of the Ada library. The comment below tells you what it does.

Package: `Ricemath_Gum.Monte_Carlo`.

Call:

```ada
procedure Monte_Carlo_Fixed_Correlated
   (Model   : not null access function (X : N.Real_Array) return N.Real;
```

Parameters, units, limits, result and errors:

> Inputs are normal with mean Mean and covariance V (row-major,
> Mean units squared); x = mean + L z, L the Cholesky factor of V.
> Work holds n*n + 2 n values. Errors in order: Invalid_Input "mean"
> (empty, nonfinite), "v" (wrong length, nonfinite, asymmetric,
> negative diagonal), "p", "work"; No_Value if V is not positive
> semidefinite or y is nonfinite; the errors of Mc_Summary.

Example:

```ada
package Monte_Carlo is new Ricemath_Gum.Monte_Carlo (N);
--  Call Monte_Carlo.Monte_Carlo_Fixed_Correlated with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Monte_Carlo_Adaptive

**In plain words:** Finds the uncertainty by trying batches of random inputs until the answer is stable. Use it when you do not know how many trials you need.

Package: `Ricemath_Gum.Monte_Carlo`.

Call:

```ada
procedure Monte_Carlo_Adaptive
   (Model              :
      not null access function (X : N.Real_Array) return N.Real;
```

Parameters, units, limits, result and errors:

> Batches of M = 10000 (more when 100 trials cannot lie outside the
> interval) trials until twice the standard deviation of the mean,
> the standard uncertainty and the symmetric limits, from the batch
> values, is at most the tolerance 0.5 * 10^(e - digits + 1), with e
> the decimal exponent of u. Digits has no unit. Errors in order:
> as Monte_Carlo_Fixed, Invalid_Input "significant_digits" (outside
> 1 .. 15); No_Convergence when Values cannot hold another batch.

Example:

```ada
package Monte_Carlo is new Ricemath_Gum.Monte_Carlo (N);
--  Call Monte_Carlo.Monte_Carlo_Adaptive with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Normal_Cdf

**In plain words:** Tells you how likely it is that a normal value is at or below a given number. The number is counted in standard deviations from the mean.

Package: `Ricemath_Gum.Normal`.

Call:

```ada
function Normal_Cdf (Z : N.Real) return N.Real_Result;
```

Parameters, units, limits, result and errors:

> Phi(z) = erfc(-z/sqrt(2))/2, dimensionless; -inf gives 0, +inf 1.
> Errors: Invalid_Input "z" if z is NaN; No_Value if not finite.

Example:

```ada
package Normal is new Ricemath_Gum.Normal (N);
--  Call Normal.Normal_Cdf with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Normal_Quantile

**In plain words:** Tells you which value has a given share of the normal values below it. It is the opposite of `normal_cdf`.

Package: `Ricemath_Gum.Normal`.

Call:

```ada
function Normal_Quantile (P : N.Real) return N.Real_Result;
```

Parameters, units, limits, result and errors:

> The x with Phi(x) = p, dimensionless, by Newton steps in the
> smaller tail with a bisection bracket; p = 1/2 gives 0.
> Errors: Invalid_Input "p" unless finite and in (0,1);
> No_Convergence after 100 steps.

Example:

```ada
package Normal is new Ricemath_Gum.Normal (N);
--  Call Normal.Normal_Quantile with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Uniform_Open

**In plain words:** Turns random bits into a random number between 0 and 1. The number is never exactly 0 and never exactly 1.

Package: `Ricemath_Gum.Sampling`.

Call:

```ada
function Uniform_Open (Bits : Interfaces.Unsigned_64) return N.Real;
```

Parameters, units, limits, result and errors:

> Next gives the next 64 random bits at each call.
> (high bits + 1/2) / 2^m in (0,1), exact; m = 53 or 24; no errors.

Example:

```ada
package Sampling is new Ricemath_Gum.Sampling (N);
--  Call Sampling.Uniform_Open with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Sample

**In plain words:** Draws one random value from a distribution that you describe. Use it to try one possible value of an input.

Package: `Ricemath_Gum.Sampling`.

Call:

```ada
function Sample
   (D    : N.Distribution;
```

Parameters, units, limits, result and errors:

> One draw of the distribution, in the units of its parameters.
> Errors in Rust order: Invalid_Input "mean", "standard_deviation",
> "lower", "mode", "upper", "scale", "degrees_of_freedom";
> No_Value for a result that is not finite; No_Convergence if the
> gamma sampler needs more than 1000 rounds.

Example:

```ada
package Sampling is new Ricemath_Gum.Sampling (N);
--  Call Sampling.Sample with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Second_Order_Standard_Uncertainty

**In plain words:** Tells you how uncertain a result is when the model bends a lot. The simple method can be too small then. Use this one when the inputs are independent and follow the normal distribution.

Package: `Ricemath_Gum.Second_Order`.

Call:

```ada
function Second_Order_Standard_Uncertainty
   (Model : not null access function (X : J.Jet_Array) return N.Jet;
```

Parameters, units, limits, result and errors:

> u_c^2 = sum_i c_i^2 u_i^2
> + sum_ij (f_ij^2/2 + c_i f_ijj) u_i^2 u_j^2, both sums over
> every i and j. X and U share the input units; the result has the
> output units. n^2 model evaluations, one per pair (i, j).
> Errors in order: Invalid_Input "x" (empty, nonfinite), "u" (wrong
> length, nonfinite or negative), "work" (wrong length); No_Value for
> a nonfinite derivative, a negative total or a nonfinite result.

Example:

```ada
package Second_Order is new Ricemath_Gum.Second_Order (N);
--  Call Second_Order.Second_Order_Standard_Uncertainty with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Student_T_Cdf

**In plain words:** Tells you how likely it is that a Student t value is at or below a given number. Use it when you have little data.

Package: `Ricemath_Gum.Student_T`.

Call:

```ada
function Student_T_Cdf (T, Nu : N.Real) return N.Real_Result;
```

Parameters, units, limits, result and errors:

> P(T <= t) for Student's t with nu degrees of freedom, in 0 .. 1.
> The tail comes from the incomplete beta fraction in compensated
> arithmetic; the work is done in Long_Float for both types.
> Errors in order: Invalid_Input "t" (NaN), "nu" (not finite or not
> positive); No_Convergence "incomplete beta fraction" after 1000
> terms; No_Value if the result is not finite.

Example:

```ada
package Student_T is new Ricemath_Gum.Student_T (N);
--  Call Student_T.Student_T_Cdf with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Student_T_Quantile

**In plain words:** Tells you which Student t value has a given share of the values below it. It is the opposite of `student_t_cdf`.

Package: `Ricemath_Gum.Student_T`.

Call:

```ada
function Student_T_Quantile (P, Nu : N.Real) return N.Real_Result;
```

Parameters, units, limits, result and errors:

> The t with P(T <= t) = p, same units as t. Newton steps on the
> logarithm of the tail inside a bisection bracket.
> Errors in order: Invalid_Input "p" (not finite or not in (0,1)),
> "nu"; No_Value "quantile overflows"; No_Convergence "quantile
> iteration" after 200 steps or "incomplete beta fraction".

Example:

```ada
package Student_T is new Ricemath_Gum.Student_T (N);
--  Call Student_T.Student_T_Quantile with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Type_A_Evaluation

**In plain words:** Part of the Ada library. The comment below tells you what it does.

Package: `Ricemath_Gum.Summary`.

Call:

```ada
procedure Type_A_Evaluation
   (Values  : N.Real_Array;
```

Parameters, units, limits, result and errors:

> Mean m = sum x / n; s = sqrt (sum (x - m)^2 / (n - 1));
> u = s / sqrt n; nu = n - 1. Sums are compensated. Units of x.
> Errors: Invalid_Input "values" (fewer than two values, nonfinite);
> No_Value for a nonfinite result.

Example:

```ada
package Summary is new Ricemath_Gum.Summary (N);
--  Call Summary.Type_A_Evaluation with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Type_A_Covariance_Of_Means

**In plain words:** Part of the Ada library. The comment below tells you what it does.

Package: `Ricemath_Gum.Summary`.

Call:

```ada
function Type_A_Covariance_Of_Means
   (X, Y : N.Real_Array) return N.Real_Result;
```

Parameters, units, limits, result and errors:

> cov (mx, my) = sum (x - mx)(y - my) / (n (n - 1)), in units of x
> times units of y. Errors: Invalid_Input "x" (fewer than two values,
> nonfinite), "y" (wrong length, nonfinite); No_Value if not finite.

Example:

```ada
package Summary is new Ricemath_Gum.Summary (N);
--  Call Summary.Type_A_Covariance_Of_Means with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Type_A_Correlation

**In plain words:** Part of the Ada library. The comment below tells you what it does.

Package: `Ricemath_Gum.Summary`.

Call:

```ada
function Type_A_Correlation (X, Y : N.Real_Array) return N.Real_Result;
```

Parameters, units, limits, result and errors:

> r = cov (mx, my) / (u (mx) u (my)), clamped to [-1, 1]; no unit.
> Errors: as above; No_Value if a mean has zero uncertainty.

Example:

```ada
package Summary is new Ricemath_Gum.Summary (N);
--  Call Summary.Type_A_Correlation with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Mc_Summary

**In plain words:** Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. Use it when you ran the trials yourself.

Package: `Ricemath_Gum.Summary`.

Call:

```ada
procedure Mc_Summary
   (Values  : in out N.Real_Array;
```

Parameters, units, limits, result and errors:

> Sorts Values. Mean, u = sqrt (sum (y - mean)^2 / (m - 1)), the
> symmetric interval (sorted y_r, y_(r+q)) and the shortest interval
> of q values with coverage p. Units of the values; p has no unit.
> Errors: Invalid_Input "values" (nonfinite, too few values for p),
> "p" (not finite or outside (0, 1)); No_Value for a bad result.

Example:

```ada
package Summary is new Ricemath_Gum.Summary (N);
--  Call Summary.Mc_Summary with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Gum_Validation

**In plain words:** Part of the Ada library. The comment below tells you what it does.

Package: `Ricemath_Gum.Summary`.

Call:

```ada
procedure Gum_Validation
   (Y, U_Expanded, Low, High, U_Mc : N.Real;
```

Parameters, units, limits, result and errors:

> Delta = 0.5 * 10^(e - digits + 1), e the decimal exponent of u_mc
> rounded to the digits. d_low = |y - U - low|, d_high = |y + U - high|;
> passed if both are at most delta. Units of y.
> Errors: Invalid_Input "y", "u_expanded", "low", "high", "u_mc",
> "significant_digits" (outside 1 .. 6), in this order.

Example:

```ada
package Summary is new Ricemath_Gum.Summary (N);
--  Call Summary.Gum_Validation with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Mc_Multivariate_Summary

**In plain words:** Part of the Ada library. The comment below tells you what it does.

Package: `Ricemath_Gum.Summary`.

Call:

```ada
procedure Mc_Multivariate_Summary
   (Values     : N.Real_Array;
```

Parameters, units, limits, result and errors:

> Values holds trials of M outputs, row-major. Estimate_i is the mean
> of column i; Covariance_ij is the sample covariance, in output
> units. Errors: Invalid_Input "values", "m", "estimate",
> "covariance"; No_Value for a nonfinite entry.

Example:

```ada
package Summary is new Ricemath_Gum.Summary (N);
--  Call Summary.Mc_Multivariate_Summary with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Mc_Coverage_Region_Factor

**In plain words:** Part of the Ada library. The comment below tells you what it does.

Package: `Ricemath_Gum.Summary`.

Call:

```ada
function Mc_Coverage_Region_Factor
   (Values     : N.Real_Array;
```

Parameters, units, limits, result and errors:

> The factor k_q such that a fraction p of the trials has Mahalanobis
> distance at most k_q, from a Cholesky factor of Covariance. Work
> holds M*M + trials values. No unit. Errors: Invalid_Input "values",
> "m", "estimate", "covariance", "p", "work"; No_Value if the
> covariance is not positive definite.

Example:

```ada
package Summary is new Ricemath_Gum.Summary (N);
--  Call Summary.Mc_Coverage_Region_Factor with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Effective_Degrees_Of_Freedom

**In plain words:** Tells you how much data supports the final uncertainty. You need it to choose the right coverage factor when some inputs come from few measurements.

Package: `Ricemath_Gum.Welch`.

Call:

```ada
function Effective_Degrees_Of_Freedom
   (C, U, Nu : N.Real_Array) return N.Real_Result;
```

Parameters, units, limits, result and errors:

> nu_eff = (sum (c_i u_i)^2)^2 / sum ((c_i u_i)^4 / nu_i), terms
> scaled by the largest |c_i u_i|. C has output/input units, U input
> units, Nu no unit. Errors in order: Invalid_Input "c" (empty,
> nonfinite), "u" (wrong length, nonfinite, negative), "nu" (wrong
> length, not positive); No_Value for a zero or overflowing result.

Example:

```ada
package Welch is new Ricemath_Gum.Welch (N);
--  Call Welch.Effective_Degrees_Of_Freedom with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Type_B_Degrees_Of_Freedom

**In plain words:** Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. You say how sure you are of that uncertainty.

Package: `Ricemath_Gum.Welch`.

Call:

```ada
function Type_B_Degrees_Of_Freedom
   (Relative_Uncertainty : N.Real) return N.Real_Result;
```

Parameters, units, limits, result and errors:

> nu = 1 / (2 r^2), r = relative uncertainty (no unit); r = 0 gives
> infinity. Errors: Invalid_Input "relative_uncertainty" (not finite,
> negative); No_Value on overflow.

Example:

```ada
package Welch is new Ricemath_Gum.Welch (N);
--  Call Welch.Type_B_Degrees_Of_Freedom with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Type_B_Rectangular

**In plain words:** Part of the Ada library. The comment below tells you what it does.

Package: `Ricemath_Gum.Welch`.

Call:

```ada
function Type_B_Rectangular (Half_Width : N.Real) return N.Real_Result;
```

Parameters, units, limits, result and errors:

> u = a / sqrt 3, a the half-width in the unit of the quantity.
> Errors: Invalid_Input "half_width" (not finite, negative).

Example:

```ada
package Welch is new Ricemath_Gum.Welch (N);
--  Call Welch.Type_B_Rectangular with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Type_B_Triangular

**In plain words:** Part of the Ada library. The comment below tells you what it does.

Package: `Ricemath_Gum.Welch`.

Call:

```ada
function Type_B_Triangular (Half_Width : N.Real) return N.Real_Result;
```

Parameters, units, limits, result and errors:

> u = a / sqrt 6. Errors: as Type_B_Rectangular.

Example:

```ada
package Welch is new Ricemath_Gum.Welch (N);
--  Call Welch.Type_B_Triangular with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Type_B_Arcsine

**In plain words:** Part of the Ada library. The comment below tells you what it does.

Package: `Ricemath_Gum.Welch`.

Call:

```ada
function Type_B_Arcsine (Half_Width : N.Real) return N.Real_Result;
```

Parameters, units, limits, result and errors:

> u = a / sqrt 2. Errors: as Type_B_Rectangular.

Example:

```ada
package Welch is new Ricemath_Gum.Welch (N);
--  Call Welch.Type_B_Arcsine with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Type_B_Trapezoidal

**In plain words:** Part of the Ada library. The comment below tells you what it does.

Package: `Ricemath_Gum.Welch`.

Call:

```ada
function Type_B_Trapezoidal
   (Half_Width, Beta : N.Real) return N.Real_Result;
```

Parameters, units, limits, result and errors:

> u = a sqrt ((1 + beta^2) / 6); beta has no unit. Errors:
> Invalid_Input "half_width", then "beta" (not finite, outside 0 .. 1).

Example:

```ada
package Welch is new Ricemath_Gum.Welch (N);
--  Call Welch.Type_B_Trapezoidal with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Type_B_Curvilinear_Trapezoidal

**In plain words:** Part of the Ada library. The comment below tells you what it does.

Package: `Ricemath_Gum.Welch`.

Call:

```ada
function Type_B_Curvilinear_Trapezoidal
   (Half_Width, D : N.Real) return N.Real_Result;
```

Parameters, units, limits, result and errors:

> u = a sqrt (1/3 + (d/a)^2 / 9); d has the unit of a. Errors:
> Invalid_Input "half_width", then "d" (not finite, outside 0 .. a).

Example:

```ada
package Welch is new Ricemath_Gum.Welch (N);
--  Call Welch.Type_B_Curvilinear_Trapezoidal with the arguments of the call above.
--  Then test the failure kind of the result, or its value.
```

### Conformity and comparison

Ada has all the functions of the conformity and comparison notes, in the child packages `Ricemath_Gum.Conformity` and `Ricemath_Gum.Comparison`: `Conformity_Probability`, `Nonconformance_Probability`, `Acceptance_Limits`, `Guard_Band_Simple`, `Acceptance_Limits_Guarded`, `Decision`, `Measurement_Capability_Index`, `Test_Uncertainty_Ratio`, `Consumer_Risk`, `Producer_Risk`, `En_Number`, the score functions, the degree of equivalence functions, the consistency check, `Consensus_Dersimonian_Laird` and `Consensus_Mandel_Paule`.
They are ports of the Rust code. A result with several values is an Ada record. Errors come back in the result type, never as an exception.
Plain call: En number of the value 1 with expanded uncertainty 2 and the reference 0 with expanded uncertainty 2 is 0.35355339. The tests replay the common reference files and check one invalid input (a negative uncertainty gives `invalid_input` with the argument name).

## Example

`ada/examples/gum_example.adb` holds the example. An AUnit test builds its text and compares it to this page, line by line. Combined and expanded uncertainty, and one error:

```ada
C : constant N.Real_Array := [-0.002173083131720221];
U : constant N.Real_Array := [0.008765454478991595];
Uc : constant N.Real_Result := Combine.Combined_Standard_Uncertainty (C, U);
Bad : constant N.Real_Result :=
  Combine.Combined_Standard_Uncertainty (Empty, Empty);
Expand : constant N.Real_Result :=
  Coverage.Expanded_Uncertainty (Uc.Value, 0.95, 9.0);
```

Output:

<!-- expected output of ada/examples/gum_example.adb -->
```text
uc =  1.904806127E-5
U =  4.308970824E-5
error = invalid input c: must hold at least one value
```

## Release notes

- 0.1.1: the Ada library has every public function of the Rust crate, with the same checks and error texts.

## Licence

MIT or Apache-2.0, at your option.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
