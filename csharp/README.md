# ricemath-gum for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-gum/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-gum/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-gum/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-gum/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-gum/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#vb)

The assembly `RiceMath.Gum` is the C# library of `ricemath-gum`. It works from C#, F# and Visual Basic.

Every measurement is a little wrong. A ruler, a scale or a sensor never gives the exact value.
This library tells you how wrong a result can be.
You give it the size of the small errors in each measured value and the rule that turns them into a result.
It gives back one number: how far the result can be from the true value.
For example, you measure a box that is 2 m long and 3 m wide, and each side is wrong by about 0.1 m.
The library tells you how wrong the area of 6 square metres can be.
Laboratories, engineers and scientists use it to report results that other people can trust.
It follows the GUM, the Guide to the Expression of Uncertainty in Measurement, and its Monte Carlo supplement.

## Install

Until then, build it from the source. Use a copy of this repository:

```text
cargo build --release -p ricemath-gum-capi
dotnet build csharp/src/RiceMath.Gum.csproj
dotnet add reference csharp/src/RiceMath.Gum.csproj
```

Run `dotnet add reference` in the folder of your own project. Then set the environment variable `RICEMATH_GUM_LIB` to the path of the C library that `cargo build` made, in `target/release/`. The library file is `libricemath_gum_capi.so` on Linux, `libricemath_gum_capi.dylib` on macOS and `ricemath_gum_capi.dll` on Windows.
You can also add a reference to the built `RiceMath.Gum.dll`.

When the package is on NuGet, this command installs it:

```text
dotnet add package RiceMath.Gum
```

The package will target `net10.0`. It will hold the C library in `runtimes/<rid>/native/` for these platforms:

| Platform | RID |
| --- | --- |
| Linux, x86-64 | `linux-x64` |
| Linux, Arm64 | `linux-arm64` |
| macOS, Intel | `osx-x64` |
| macOS, Apple silicon | `osx-arm64` |
| Windows, x86-64 | `win-x64` |
| Windows, Arm64 | `win-arm64` |

Every one of these platforms is built by `.github/workflows/c-release.yml` or `.github/workflows/release-ci.yml`, so none is missing.
On any other platform (for example 32-bit or Linux with musl) the package has no library: build it yourself (below) and set `RICEMATH_GUM_LIB`.

The assembly looks for it in this order:

1. The file that the environment variable `RICEMATH_GUM_LIB` names.
2. The library of the package, in the `runtimes` folder next to the assembly.
3. The system search path.

When none works, the exception names `RICEMATH_GUM_LIB` and the file that it expected.

## Quick start

```csharp
using System;
using RiceMath.Gum;

double uc = Gum.CombinedStandardUncertainty(new[] { 3.0, 4.0 }, new[] { 1.0, 1.0 });
Console.WriteLine("Combined standard uncertainty: " + uc);
```

```text
Combined standard uncertainty: 5
```

### The same call in F#

```fsharp
open RiceMath.Gum

let uc = Gum.CombinedStandardUncertainty([| 3.0; 4.0 |], [| 1.0; 1.0 |])
printfn "Combined standard uncertainty: %g" uc
```

### The same call in Visual Basic

```vb
Imports RiceMath.Gum

Module Program
    Sub Main()
        Dim uc As Double = Gum.CombinedStandardUncertainty({3.0, 4.0}, {1.0, 1.0})
        Console.WriteLine("Combined standard uncertainty: " & uc)
    End Sub
End Module
```

Visual Basic cannot pass an array where a `ReadOnlySpan` is the parameter type in every case. If the compiler refuses, pass `New Double() {3.0, 4.0}.AsSpan()`.

## How to read an error

A call that the C library rejects throws one `GumException`. It never returns a number as an error code. The property `Kind` is an `ErrorKind` value: `InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic` or `UnknownError`. The other properties give the fields of the error: `Field` (the name of the bad input), `Position` (its place), `Reason`, `Expected`, `Found`, `ExpectedValue` and `FoundValue`. The message joins them. The process goes on.

```csharp
try
{
    Gum.CoverageFactor(1.5, 10);
}
catch (GumException e)
{
    Console.WriteLine(e.Message);
    Console.WriteLine(e.Kind);
}
```

```text
InvalidInput: p: must be finite and strictly between 0 and 1 (argument 0)
InvalidInput
```

An exception that your own model or random source throws inside a call does not cross the C code. The library stops the run, then throws the same exception again in C#.

## Functions

Each function is a static method of the class `Gum`. A function that has a single-precision form has an overload with `float`. A slice is a `ReadOnlySpan<double>` or `ReadOnlySpan<float>`. A list that the library fills is a `Span`. A model is a delegate (`Model`, `ModelF32`, `TaylorModel` or `TaylorModelF32`) and a random source is a `Func<ulong>`. Results with several numbers are `readonly record struct` values.

Each function below shows its C# signature, what its inputs mean, the unit and what it returns.

### `CombinedStandardUncertainty`

**In plain words:** Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. Use it when the inputs are not linked to each other.

- **Signature:**
  - `double CombinedStandardUncertainty(ReadOnlySpan<double> c, ReadOnlySpan<double> u)`
  - `float CombinedStandardUncertainty(ReadOnlySpan<float> c, ReadOnlySpan<float> u)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | span of `double` or `float` | in the unit of the result per unit of each input | the sensitivity coefficients, in the unit of the result per unit of each input | Each must be finite. The list must have at least one value. |
| `u` | span of `double` or `float` | in the unit of each input | the standard uncertainties of the inputs, in the unit of each input | Each must be finite and not negative. The list must be as long as `c`. |

- **Result:** The combined standard uncertainty, in the unit of the result.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `CombinedStandardUncertaintyCorrelated`

**In plain words:** Tells you how uncertain a result is when some inputs are linked to each other. You give the strength of each link as a correlation number.

- **Signature:**
  - `double CombinedStandardUncertaintyCorrelated(ReadOnlySpan<double> c, ReadOnlySpan<double> u, ReadOnlySpan<double> r)`
  - `float CombinedStandardUncertaintyCorrelated(ReadOnlySpan<float> c, ReadOnlySpan<float> u, ReadOnlySpan<float> r)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | span of `double` or `float` | in the unit of the result per unit of each input | the sensitivity coefficients, in the unit of the result per unit of each input | Each must be finite. |
| `u` | span of `double` or `float` | in the unit of each input | the standard uncertainties, in the unit of each input | Each must be finite and not negative. |
| `r` | span of `double` or `float` | with no unit | the correlation matrix, with no unit, as a flat list row by row | It must hold n times n values. Each value is from -1 to 1, the matrix is symmetric, and the diagonal is 1. |

- **Result:** The combined standard uncertainty, in the unit of the result.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `CombinedStandardUncertaintyCovariance`

**In plain words:** Tells you how uncertain a result is when you know the covariance table of the inputs. Use it when you have covariances and not correlations.

- **Signature:**
  - `double CombinedStandardUncertaintyCovariance(ReadOnlySpan<double> c, ReadOnlySpan<double> v)`
  - `float CombinedStandardUncertaintyCovariance(ReadOnlySpan<float> c, ReadOnlySpan<float> v)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | span of `double` or `float` | in the unit of the result per unit of each input | the sensitivity coefficients, in the unit of the result per unit of each input | Each must be finite. |
| `v` | span of `double` or `float` | in the product of the units of the two inputs | the covariance matrix as a flat list row by row, in the product of the units of the two inputs | It must hold n times n values. It is symmetric, and the diagonal values are not negative. |

- **Result:** The combined standard uncertainty, in the unit of the result.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `OutputCovariance`

**In plain words:** Tells you how several results vary together, when you know how each result changes with each input and how the inputs vary together.

- **Signature:**
  - `uint OutputCovariance(ReadOnlySpan<double> c, int m, ReadOnlySpan<double> v, Span<double> covariance)`
  - `uint OutputCovariance(ReadOnlySpan<float> c, int m, ReadOnlySpan<float> v, Span<float> covariance)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | span of `double` or `float` | in the unit of the result per unit of each input | the sensitivity matrix: `m` rows, one row for each result, in the unit of the result per unit of each input | Each value must be finite. |
| `m` | `int` | with no unit | the number of results, with no unit | It must be 1 or more. |
| `v` | span of `double` or `float` | in the product of the input units | the covariance matrix of the inputs, in the product of the input units | It must be square and symmetric. |
| `out` | span of `double` or `float` | none | the buffer for the answer | It must hold `m*m` values. |

- **Result:** No value. It writes the output covariance matrix into `out`, row by row, in the product of the result units.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `OutputCorrelation`

**In plain words:** Turns a covariance matrix of results into a correlation matrix, so you can see how strongly the results are linked.

- **Signature:**
  - `uint OutputCorrelation(ReadOnlySpan<double> uY, int m, Span<double> correlation)`
  - `uint OutputCorrelation(ReadOnlySpan<float> uY, int m, Span<float> correlation)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `uy` | span of `double` or `float` | in the product of the result units | the covariance matrix of the results, in the product of the result units | It must be square, with `m*m` values and no negative diagonal value. |
| `m` | `int` | with no unit | the number of results, with no unit | It must be 1 or more. |
| `out` | span of `double` or `float` | none | the buffer for the answer | It must hold `m*m` values. |

- **Result:** No value. It writes the correlation matrix into `out`, with no unit. Each value is between -1 and 1.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `SensitivityCoefficients`

**In plain words:** Tells you how much the result changes when you change one input a little. It does this for every input, and it also gives you the result itself. You write the model one time and the library does the rest.

- **Signature:**
  - `double SensitivityCoefficients(TaylorModel model, ReadOnlySpan<double> x, Span<double> c)`
  - `float SensitivityCoefficients(TaylorModelF32 model, ReadOnlySpan<float> x, Span<float> c)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model[Dual[T]]` | none | your model, written with the `Model` trait | none |
| `x` | span of `double` or `float` | in their own units | the input values, in their own units | Each must be finite. The list must have at least one value. |
| `work` | `[]Dual[T]` | none | a work list of dual numbers, as long as `x` | none |
| `c` | span of `double` or `float` | none | an output list, as long as `x` | The function writes the coefficients here. |

- **Result:** The value of the model at `x`, in the unit of the result. The function also fills `c`.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `MixedDerivatives`

**In plain words:** Tells you how the result changes when you change two inputs together. You need it when the first-order sensitivities are not enough.

- **Signature:**
  - `double MixedDerivatives(TaylorModel model, ReadOnlySpan<double> x, int i, int j)`
  - `float MixedDerivatives(TaylorModelF32 model, ReadOnlySpan<float> x, int i, int j)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model[Jet[T]]` | none | your model, written with the `Model` trait | none |
| `x` | span of `double` or `float` | in their own units | the input values, in their own units | Each must be finite. The list must have at least one value. |
| `i` | `int` | none | the index of the first input, from 0 to the length of `x` minus 1 | none |
| `j` | `int` | none | the index of the second input, from 0 to the length of `x` minus 1 | none |
| `work` | `[]Jet[T]` | none | a work list of jets, as long as `x` | none |

- **Result:** The value of the model and its derivatives up to order three along the two chosen inputs.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `SecondOrderStandardUncertainty`

**In plain words:** Tells you how uncertain a result is when the model bends a lot. The simple method can be too small then. Use this one when the inputs are independent and follow the normal distribution.

- **Signature:**
  - `double SecondOrderStandardUncertainty(TaylorModel model, ReadOnlySpan<double> x, ReadOnlySpan<double> u)`
  - `float SecondOrderStandardUncertainty(TaylorModelF32 model, ReadOnlySpan<float> x, ReadOnlySpan<float> u)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model[Jet[T]]` | none | your model, written with the `Model` trait | none |
| `x` | span of `double` or `float` | in their own units | the input values, in their own units | Each must be finite. The list must have at least one value. |
| `u` | span of `double` or `float` | in the unit of each input | the standard uncertainties, in the unit of each input | Each must be finite and not negative. The list must be as long as `x`. |
| `work` | `[]Jet[T]` | none | a work list of jets, as long as `x` | none |

- **Result:** The combined standard uncertainty with second-order terms, in the unit of the result.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `EffectiveDegreesOfFreedom`

**In plain words:** Tells you how much data supports the final uncertainty. You need it to choose the right coverage factor when some inputs come from few measurements.

- **Signature:**
  - `double EffectiveDegreesOfFreedom(ReadOnlySpan<double> c, ReadOnlySpan<double> u, ReadOnlySpan<double> nu)`
  - `float EffectiveDegreesOfFreedom(ReadOnlySpan<float> c, ReadOnlySpan<float> u, ReadOnlySpan<float> nu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | span of `double` or `float` | in the unit of the result per unit of each input | the sensitivity coefficients, in the unit of the result per unit of each input | Each must be finite. |
| `u` | span of `double` or `float` | in the unit of each input | the standard uncertainties, in the unit of each input | Each must be finite and not negative. |
| `nu` | span of `double` or `float` | with no unit | the degrees of freedom of each input, with no unit | Each must be greater than 0. Infinity is allowed. |

- **Result:** The effective degrees of freedom, with no unit. It can be infinity.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `TypeBDegreesOfFreedom`

**In plain words:** Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. You say how sure you are of that uncertainty.

- **Signature:**
  - `double TypeBDegreesOfFreedom(double relativeUncertainty)`
  - `float TypeBDegreesOfFreedom(float relativeUncertainty)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `relativeUncertainty` | `double` or `float` | with no unit | how uncertain the uncertainty itself is, as a fraction with no unit | It must be finite and not negative. A value of 0.25 means 25 percent. |

- **Result:** The degrees of freedom, with no unit. A value of 0 gives infinity.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `TypeAEvaluation`

**In plain words:** Finds the best value and its uncertainty from repeated measurements of the same thing.

- **Signature:**
  - `double TypeAEvaluation(ReadOnlySpan<double> values)`
  - `float TypeAEvaluation(ReadOnlySpan<float> values)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | span of `double` or `float` | in their own unit | the repeated observations, in their own unit | Each must be finite. You need at least 2. |

- **Result:** A record with the mean, the sample standard deviation, the standard uncertainty of the mean (the deviation divided by the square root of n) and the degrees of freedom (n - 1, with no unit).

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `TypeACovarianceOfMeans`

**In plain words:** Tells you how the means of two series of paired observations vary together.

- **Signature:**
  - `double TypeACovarianceOfMeans(ReadOnlySpan<double> x, ReadOnlySpan<double> y)`
  - `float TypeACovarianceOfMeans(ReadOnlySpan<float> x, ReadOnlySpan<float> y)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | span of `double` or `float` | in their own unit | the first series of observations, in their own unit | Each must be finite. You need at least 2. |
| `y` | span of `double` or `float` | in its own unit | the second series, in its own unit | It must have as many values as `x`. |

- **Result:** The covariance of the two means, in the product of the two units.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `TypeACorrelation`

**In plain words:** Tells you how strongly two series of paired observations are linked, as a number from -1 to 1.

- **Signature:**
  - `double TypeACorrelation(ReadOnlySpan<double> x, ReadOnlySpan<double> y)`
  - `float TypeACorrelation(ReadOnlySpan<float> x, ReadOnlySpan<float> y)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | span of `double` or `float` | in their own unit | the first series of observations, in their own unit | Each must be finite. You need at least 2. |
| `y` | span of `double` or `float` | in its own unit | the second series, in its own unit | It must have as many values as `x`. |

- **Result:** The correlation, with no unit, from -1 to 1.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `TypeBRectangular`

**In plain words:** Turns the limits of a value into a standard uncertainty when every value between the limits is equally likely.

- **Signature:**
  - `double TypeBRectangular(double halfWidth)`
  - `float TypeBRectangular(float halfWidth)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `halfWidth` | `double` or `float` | in the unit of the quantity | the distance from the centre to a limit, in the unit of the quantity | It must be finite and not negative. |

- **Result:** The standard uncertainty, in the unit of the half-width.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `TypeBTriangular`

**In plain words:** Turns the limits of a value into a standard uncertainty when values near the centre are more likely than values near the limits.

- **Signature:**
  - `double TypeBTriangular(double halfWidth)`
  - `float TypeBTriangular(float halfWidth)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `halfWidth` | `double` or `float` | in the unit of the quantity | the distance from the centre to a limit, in the unit of the quantity | It must be finite and not negative. |

- **Result:** The standard uncertainty, in the unit of the half-width.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `TypeBArcsine`

**In plain words:** Turns the limits of a value into a standard uncertainty when the value swings between the limits and is most often near them.

- **Signature:**
  - `double TypeBArcsine(double halfWidth)`
  - `float TypeBArcsine(float halfWidth)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `halfWidth` | `double` or `float` | in the unit of the quantity | the distance from the centre to a limit, in the unit of the quantity | It must be finite and not negative. |

- **Result:** The standard uncertainty, in the unit of the half-width.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `TypeBTrapezoidal`

**In plain words:** Turns the limits of a value into a standard uncertainty when the distribution is a trapezoid: flat in the middle and sloped at the ends.

- **Signature:**
  - `double TypeBTrapezoidal(double halfWidth, double beta)`
  - `float TypeBTrapezoidal(float halfWidth, float beta)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `halfWidth` | `double` or `float` | in the unit of the quantity | the distance from the centre to a limit, in the unit of the quantity | It must be finite and not negative. |
| `beta` | `double` or `float` | with no unit | the ratio of the flat half-width to the full half-width, with no unit | It must be from 0 to 1. |

- **Result:** The standard uncertainty, in the unit of the half-width.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `TypeBCurvilinearTrapezoidal`

**In plain words:** Turns the limits of a value into a standard uncertainty when the limits themselves are not exact, as for a volume that depends on temperature.

- **Signature:**
  - `double TypeBCurvilinearTrapezoidal(double halfWidth, double d)`
  - `float TypeBCurvilinearTrapezoidal(float halfWidth, float d)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `halfWidth` | `double` or `float` | in the unit of the quantity | the half-width of the outer limits, in the unit of the quantity | It must be finite and not negative. |
| `d` | `double` or `float` | in the same unit | how much the limits can move, in the same unit | It must be from 0 to the half-width. |

- **Result:** The standard uncertainty, in the unit of the half-width.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `NormalCdf`

**In plain words:** Tells you how likely it is that a normal value is at or below a given number. The number is counted in standard deviations from the mean.

- **Signature:**
  - `double NormalCdf(double z)`
  - `float NormalCdf(float z)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `double` or `float` | with no unit | the value, in standard deviations, with no unit | It can be any number, and it can be infinity. It cannot be NaN. |

- **Result:** The cumulative probability, from 0 to 1.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `NormalQuantile`

**In plain words:** Tells you which value has a given share of the normal values below it. It is the opposite of `normal_cdf`.

- **Signature:**
  - `double NormalQuantile(double p)`
  - `float NormalQuantile(float p)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | with no unit | the cumulative probability, with no unit | It must be finite and strictly between 0 and 1. |

- **Result:** The value, in standard deviations, with no unit.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `StudentTCdf`

**In plain words:** Tells you how likely it is that a Student t value is at or below a given number. Use it when you have little data.

- **Signature:**
  - `double StudentTCdf(double t, double nu)`
  - `float StudentTCdf(float t, float nu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `double` or `float` | with no unit | the value, with no unit | It must not be NaN. |
| `nu` | `double` or `float` | with no unit | the degrees of freedom, with no unit | It must be finite and greater than 0. It can be a fraction. |

- **Result:** The cumulative probability, from 0 to 1.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `StudentTQuantile`

**In plain words:** Tells you which Student t value has a given share of the values below it. It is the opposite of `student_t_cdf`.

- **Signature:**
  - `double StudentTQuantile(double p, double nu)`
  - `float StudentTQuantile(float p, float nu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | with no unit | the cumulative probability, with no unit | It must be finite and strictly between 0 and 1. |
| `nu` | `double` or `float` | with no unit | the degrees of freedom, with no unit | It must be finite and greater than 0. |

- **Result:** The t value, with no unit.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `CoverageFactor`

**In plain words:** Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. Use 0.95 for the usual range of 95 in 100.

- **Signature:**
  - `double CoverageFactor(double p, double nu)`
  - `float CoverageFactor(float p, float nu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | with no unit | the coverage probability, with no unit | It must be finite and strictly between 0 and 1. |
| `nu` | `double` or `float` | with no unit | the degrees of freedom, with no unit | It must be greater than 0. Infinity selects the normal distribution. |

- **Result:** The coverage factor k, with no unit.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `ExpandedUncertainty`

**In plain words:** Tells you the wide range around your result that holds the true value with the chance you want. It is the number that you report with a result.

- **Signature:**
  - `double ExpandedUncertainty(double uC, double p, double nu)`
  - `float ExpandedUncertainty(float uC, float p, float nu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `uc` | `double` or `float` | in the unit of the result | the combined standard uncertainty, in the unit of the result | It must be finite and not negative. |
| `p` | `double` or `float` | with no unit | the coverage probability, with no unit | It must be finite and strictly between 0 and 1. |
| `nu` | `double` or `float` | with no unit | the degrees of freedom, with no unit | It must be greater than 0. Infinity is allowed. |

- **Result:** The expanded uncertainty, in the unit of the result.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `CoverageProbability`

**In plain words:** Tells you how likely it is that the true value is inside a range of a given width. It is the opposite of `coverage_factor`.

- **Signature:**
  - `double CoverageProbability(double k, double nu)`
  - `float CoverageProbability(float k, float nu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` or `float` | with no unit | the coverage factor, with no unit | It must not be negative. Infinity is allowed. |
| `nu` | `double` or `float` | with no unit | the degrees of freedom, with no unit | It must be greater than 0. Infinity is allowed. |

- **Result:** The coverage probability, from 0 to 1. A `k` of infinity gives 1.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `CoverageFactorTrapezoidal`

**In plain words:** Gives the coverage factor for an input that follows a symmetric trapezoid distribution. Use it when the limits of the input are known but its shape is not a bell.

- **Signature:**
  - `double CoverageFactorTrapezoidal(double p, double beta)`
  - `float CoverageFactorTrapezoidal(float p, float beta)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | with no unit | the coverage probability, with no unit | It must be greater than 0 and less than 1. |
| `beta` | `double` or `float` | with no unit | the ratio of the flat top to the full base, with no unit | It must be from 0 to 1. |

- **Result:** The coverage factor, with no unit.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `CoverageProbabilityTrapezoidal`

**In plain words:** Tells you how likely a value of a symmetric trapezoid distribution is to fall within a given number of standard deviations of the centre.

- **Signature:**
  - `double CoverageProbabilityTrapezoidal(double k, double beta)`
  - `float CoverageProbabilityTrapezoidal(float k, float beta)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` or `float` | with no unit | the coverage factor, with no unit | It must be finite and not negative. |
| `beta` | `double` or `float` | with no unit | the ratio of the flat top to the full base, with no unit | It must be from 0 to 1. |

- **Result:** The coverage probability, with no unit, from 0 to 1.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `CoverageFactorArcsine`

**In plain words:** Gives the coverage factor for an input that follows an arcsine (U-shaped) distribution, for example a value that swings between two limits.

- **Signature:**
  - `double CoverageFactorArcsine(double p)`
  - `float CoverageFactorArcsine(float p)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | with no unit | the coverage probability, with no unit | It must be greater than 0 and less than 1. |

- **Result:** The coverage factor, with no unit.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `CoverageRegionProbability`

**In plain words:** Tells you how likely the true values of several outputs are to be inside a round region around the estimate, when the outputs follow a normal distribution.

- **Signature:**
  - `double CoverageRegionProbability(double k, uint m)`
  - `float CoverageRegionProbability(float k, uint m)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` or `float` | with no unit | the radius of the region, in standard deviations, with no unit | It must be finite and not negative. |
| `m` | `uint32` | with no unit | the number of outputs, with no unit | It must be 1 or more. |

- **Result:** The probability, with no unit, from 0 to 1.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `CoverageRegionFactor`

**In plain words:** Gives the radius of the round region that holds a chosen share of the likely values of several outputs.

- **Signature:**
  - `double CoverageRegionFactor(double p, uint m)`
  - `float CoverageRegionFactor(float p, uint m)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | with no unit | the coverage probability, with no unit | It must be greater than 0 and less than 1. |
| `m` | `uint32` | with no unit | the number of outputs, with no unit | It must be 1 or more. |

- **Result:** The radius `k`, in standard deviations, with no unit.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `UncertaintyBudget`

**In plain words:** Does the whole job in one call. It finds the result, its uncertainty and the range to report. Use it when you want one answer and not each step.

- **Signature:**
  - `double UncertaintyBudget(TaylorModel model, ReadOnlySpan<double> x, ReadOnlySpan<double> u, ReadOnlySpan<double> nu, ReadOnlySpan<double> r, double p, Span<double> c)`
  - `float UncertaintyBudget(TaylorModelF32 model, ReadOnlySpan<float> x, ReadOnlySpan<float> u, ReadOnlySpan<float> nu, ReadOnlySpan<float> r, float p, Span<float> c)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model[Dual[T]]` | none | your model, written with the `Model` trait | none |
| `x` | span of `double` or `float` | in their own units | the input values, in their own units | Each must be finite. The list must have at least one value. |
| `u` | span of `double` or `float` | in the unit of each input | the standard uncertainties, in the unit of each input | Each must be finite and not negative. |
| `nu` | span of `double` or `float` | with no unit | the degrees of freedom of each input, with no unit | Each must be greater than 0. Infinity is allowed. |
| `r` | span of `double` or `float` | none | the correlation matrix, or none | If you give it, every `nu` must be infinity. |
| `p` | `double` or `float` | with no unit | the coverage probability, with no unit | It must be finite and strictly between 0 and 1. |
| `work` | `[]Dual[T]` | none | a work list of dual numbers, as long as `x` | none |
| `c` | span of `double` or `float` | none | an output list, as long as `x`, for the sensitivity coefficients | none |

- **Result:** A budget with the result `y`, the combined standard uncertainty, the effective degrees of freedom, the coverage factor and the expanded uncertainty.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `UncertaintyContributions`

**In plain words:** Tells you how much each input adds to the combined uncertainty, in the unit of the result.

- **Signature:**
  - `double UncertaintyContributions(ReadOnlySpan<double> c, ReadOnlySpan<double> u, Span<double> contributions)`
  - `float UncertaintyContributions(ReadOnlySpan<float> c, ReadOnlySpan<float> u, Span<float> contributions)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | span of `double` or `float` | in the unit of the result per unit of each input | the sensitivity coefficients, in the unit of the result per unit of each input | Each must be finite. |
| `u` | span of `double` or `float` | in the unit of each input | the standard uncertainties of the inputs, in the unit of each input | Each must be finite and not negative. |
| `out` | span of `double` or `float` | none | the buffer for the answer | It must be as long as `c`. |

- **Result:** The combined standard uncertainty, in the unit of the result. It also writes the absolute contribution of each input into `out`.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `ContributionShares`

**In plain words:** Tells you what share of the total variance each input causes, so you can see which input to improve first.

- **Signature:**
  - `double ContributionShares(ReadOnlySpan<double> c, ReadOnlySpan<double> u, Span<double> contributions)`
  - `float ContributionShares(ReadOnlySpan<float> c, ReadOnlySpan<float> u, Span<float> contributions)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | span of `double` or `float` | in the unit of the result per unit of each input | the sensitivity coefficients, in the unit of the result per unit of each input | Each must be finite. |
| `u` | span of `double` or `float` | in the unit of each input | the standard uncertainties of the inputs, in the unit of each input | Each must be finite and not negative. |
| `out` | span of `double` or `float` | none | the buffer for the answer | It must be as long as `c`. |

- **Result:** The combined standard uncertainty, in the unit of the result. It also writes the share of each input into `out`, with no unit. The shares add up to 1.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `RelativeUncertaintyPowerModel`

**In plain words:** Gives the relative uncertainty of a result that is a product of inputs, each raised to a power. Use it for rules such as area = length times width.

- **Signature:**
  - `double RelativeUncertaintyPowerModel(ReadOnlySpan<double> p, ReadOnlySpan<double> x, ReadOnlySpan<double> u)`
  - `float RelativeUncertaintyPowerModel(ReadOnlySpan<float> p, ReadOnlySpan<float> x, ReadOnlySpan<float> u)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | span of `double` or `float` | with no unit | the exponent of each input, with no unit | Each must be finite. |
| `x` | span of `double` or `float` | in their own units | the values of the inputs, in their own units | Each must be finite and not zero. |
| `u` | span of `double` or `float` | in the unit of each input | the standard uncertainties of the inputs, in the unit of each input | Each must be finite and not negative. |

- **Result:** The relative uncertainty of the result, with no unit.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `UniformOpen`

**In plain words:** Turns random bits into a random number between 0 and 1. The number is never exactly 0 and never exactly 1.

- **Signature:**
  - `double UniformOpen(ulong bits)`
  - `float UniformOpenF32(ulong bits)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `bits` | `uint64` | none | 64 random bits as an unsigned integer | Any value is allowed. |

- **Result:** A number strictly between 0 and 1, with no unit.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `Sample`

**In plain words:** Draws one random value from a distribution that you describe. Use it to try one possible value of an input.

- **Signature:**
  - `double Sample(Distribution distribution, Func<ulong> rng)`
  - `float Sample(DistributionF32 distribution, Func<ulong> rng)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distribution` | `Distribution[T]` | none | one of normal (mean and standard deviation), rectangular (lower and upper), triangular (lower, mode and upper), arcsine (lower and upper) or Student t (mean, scale and degrees of freedom) | The numbers are in the unit of the quantity. |
| `rng` | `RandomSource` | none | your random source | none |

- **Result:** One random value, in the unit of the quantity.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `McMultivariateSummary`

**In plain words:** Finds the mean and the covariance of several outputs from the trials of a Monte Carlo run.

- **Signature:**
  - `uint McMultivariateSummary(ReadOnlySpan<double> values, int m, Span<double> estimate, Span<double> covariance)`
  - `uint McMultivariateSummary(ReadOnlySpan<float> values, int m, Span<float> estimate, Span<float> covariance)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | span of `double` or `float` | none | the trials, row by row: each row holds the `m` outputs of one trial | Each must be finite. |
| `m` | `int` | with no unit | the number of outputs, with no unit | It must be 1 or more. |
| `estimate` | span of `double` or `float` | none | the buffer for the means | It must hold `m` values. |
| `covariance` | span of `double` or `float` | none | the buffer for the covariance matrix | It must hold `m*m` values. |

- **Result:** No value. It writes the means into `estimate` and the sample covariance matrix into `covariance`, in the units of the outputs.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `McCoverageRegionFactor`

**In plain words:** Finds the radius of the region that holds a chosen share of the Monte Carlo trials of several outputs.

- **Signature:**
  - `double McCoverageRegionFactor(ReadOnlySpan<double> values, int m, ReadOnlySpan<double> estimate, ReadOnlySpan<double> covariance, double p, Span<double> work)`
  - `float McCoverageRegionFactor(ReadOnlySpan<float> values, int m, ReadOnlySpan<float> estimate, ReadOnlySpan<float> covariance, float p, Span<float> work)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | span of `double` or `float` | none | the trials, row by row: each row holds the `m` outputs of one trial | Each must be finite. |
| `m` | `int` | with no unit | the number of outputs, with no unit | It must be 1 or more. |
| `estimate` | span of `double` or `float` | none | the means of the outputs | It must hold `m` values. |
| `covariance` | span of `double` or `float` | none | the covariance matrix of the outputs | It must hold `m*m` values. |
| `p` | `double` or `float` | with no unit | the coverage probability, with no unit | It must be greater than 0 and less than 1. |
| `work` | span of `double` or `float` | none | the buffer for the work | Its length must be `m*m` plus the number of trials. |

- **Result:** The radius of the region, with no unit.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `MonteCarloFixed`

**In plain words:** Finds the uncertainty of a result by trying a fixed number of random inputs. Use it when the simple method does not fit your model.

- **Signature:**
  - `McSummary MonteCarloFixed(Model model, ReadOnlySpan<Distribution> inputs, Func<ulong> rng, double p, Span<double> x, Span<double> values)`
  - `McSummaryF32 MonteCarloFixed(ModelF32 model, ReadOnlySpan<DistributionF32> inputs, Func<ulong> rng, float p, Span<float> x, Span<float> values)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model[Plain[T]]` | none | your model, written with the `Model` trait | none |
| `inputs` | `[]Distribution[T]` | none | one distribution for each input | The list must have at least one value. The inputs are independent. |
| `rng` | `RandomSource` | none | your random source | none |
| `p` | `double` or `float` | with no unit | the coverage probability, with no unit | It must be finite and strictly between 0 and 1. |
| `x` | span of `double` or `float` | none | a work list as long as `inputs` | none |
| `values` | span of `double` or `float` | none | a list for the model values | Its length is the number of trials. |

- **Result:** A summary with the mean, the standard uncertainty and the ranges, in the unit of the result.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `MonteCarloFixedCorrelated`

**In plain words:** Runs a Monte Carlo simulation for inputs that are linked, and gives the mean, the uncertainty and a coverage interval of the result.

- **Signature:**
  - `McSummary MonteCarloFixedCorrelated(Model model, ReadOnlySpan<double> mean, ReadOnlySpan<double> v, Func<ulong> rng, double p, Span<double> work, Span<double> values)`
  - `McSummaryF32 MonteCarloFixedCorrelated(ModelF32 model, ReadOnlySpan<float> mean, ReadOnlySpan<float> v, Func<ulong> rng, float p, Span<float> work, Span<float> values)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model[Plain[T]]` | none | the rule that turns the inputs into the result | none |
| `mean` | span of `double` or `float` | in its own unit | the mean of each input, in its own unit | Each must be finite. |
| `v` | span of `double` or `float` | in the product of the input units | the covariance matrix of the inputs, in the product of the input units | none |
| `rng` | `RandomSource` | none | the random source | none |
| `p` | `double` or `float` | with no unit | the coverage probability, with no unit | It must be greater than 0 and less than 1. |
| `work` | span of `double` or `float` | none | the buffer for the work | none |
| `values` | span of `double` or `float` | none | the buffer for the model values | Its length is the number of trials. |

- **Result:** A summary with the mean, the standard uncertainty, the symmetric interval and the shortest interval of the result, in the unit of the result.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `MonteCarloAdaptive`

**In plain words:** Finds the uncertainty by trying batches of random inputs until the answer is stable. Use it when you do not know how many trials you need.

- **Signature:**
  - `McResult MonteCarloAdaptive(Model model, ReadOnlySpan<Distribution> inputs, Func<ulong> rng, double p, uint significantDigits, Span<double> x, Span<double> values)`
  - `McResultF32 MonteCarloAdaptive(ModelF32 model, ReadOnlySpan<DistributionF32> inputs, Func<ulong> rng, float p, uint significantDigits, Span<float> x, Span<float> values)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model[Plain[T]]` | none | your model, written with the `Model` trait | none |
| `inputs` | `[]Distribution[T]` | none | one distribution for each input | The list must have at least one value. |
| `rng` | `RandomSource` | none | your random source | none |
| `p` | `double` or `float` | with no unit | the coverage probability, with no unit | It must be finite and strictly between 0 and 1. |
| `significantDigits` | `uint32` | none | how many digits must be stable, from 1 to 15 | none |
| `x` | span of `double` or `float` | none | a work list as long as `inputs` | none |
| `values` | span of `double` or `float` | none | a list for the model values | Its length is the most trials the run can make. |

- **Result:** The summary, the number of trials, the number of batches and the numerical tolerance.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `McSummary`

**In plain words:** Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. Use it when you ran the trials yourself.

- **Signature:**
  - `McSummary McSummary(Span<double> values, double p)`
  - `McSummaryF32 McSummary(Span<float> values, float p)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | span of `double` or `float` | in the unit of the result | the model values of all trials, in the unit of the result | Each must be finite. The function sorts the list in place. You need enough values for the chosen `p`. |
| `p` | `double` or `float` | with no unit | the coverage probability, with no unit | It must be finite and strictly between 0 and 1. |

- **Result:** The mean, the standard uncertainty, and the ends of the symmetric range and of the shortest range.

- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `GumValidation`

**In plain words:** Checks a result of the GUM method against the Monte Carlo result, and tells you the difference between the two ranges.

- **Signature:**
  - `double GumValidation(double y, double uExpanded, double low, double high, double uMc, uint significantDigits)`
  - `float GumValidation(float y, float uExpanded, float low, float high, float uMc, uint significantDigits)`
- **Inputs:** `y` is the result of the GUM method. `uExpanded` is its expanded uncertainty. `low` and `high` are the ends of the Monte Carlo range. `uMc` is the Monte Carlo standard uncertainty. `significantDigits` is the number of digits that you ask for in the uncertainty. All values are in the unit of the result.
- **Result:** The largest difference between the two pairs of range ends, in the unit of the result.
- **Errors:** a `GumException`. Read `Kind`, `Field` and `Reason`.

### `ConformityProbability`

**In plain words:** Tells you how likely it is that the true value is inside a tolerance, given a measured value and its standard uncertainty.

```csharp
double ConformityProbability(double y, double u, double nu, double? lower, double? upper)
```

**Inputs:**
- `y`: the measured value.
- `u`: the standard uncertainty, in the unit of `y`. It must be finite and greater than 0.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Use infinity for the normal distribution.
- `lower`, `upper`: the tolerance limits, in the unit of `y`. `lower` must be below `upper`. A limit of minus or plus infinity is one-sided.

Each method has a `double` form and a `float` form. A limit of type `double?` or `float?` that is `null` is absent.

**Result:** The probability, from 0 to 1.

**Errors:** `y` or `u` is not finite, `u` is 0 or negative, `nu` is NaN or not above 0, or `lower` is NaN or not below `upper`. The method throws a `GumException` with the kind `InvalidInput`.

### `NonconformanceProbability`

**In plain words:** Tells you how likely it is that the true value is outside a tolerance.

```csharp
double NonconformanceProbability(double y, double u, double nu, double? lower, double? upper)
```

**Inputs:**
- `y`: the measured value.
- `u`: the standard uncertainty, in the unit of `y`. It must be finite and greater than 0.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Use infinity for the normal distribution.
- `lower`, `upper`: the tolerance limits, in the unit of `y`. `lower` must be below `upper`. A limit of minus or plus infinity is one-sided.

Each method has a `double` form and a `float` form. A limit of type `double?` or `float?` that is `null` is absent.

**Result:** The probability, from 0 to 1.

**Errors:** The same as for `ConformityProbability`: `y` or `u` is not finite, `u` is 0 or negative, `nu` is NaN or not above 0, or `lower` is NaN or not below `upper`. The method throws a `GumException` with the kind `InvalidInput`.

### `AcceptanceLimits`

**In plain words:** Gives the range of measured values for which the conformity probability is at least a chosen value.

```csharp
(double, double) AcceptanceLimits(double lower, double upper, double u, double minProbability)
```

**Inputs:**
- `lower`, `upper`: the tolerance limits. A limit of minus or plus infinity is one-sided.
- `u`: the standard uncertainty, in the unit of the limits. It must be finite and greater than 0.
- `minProbability`: with no unit, strictly between 0 and 1.

Each method has a `double` form and a `float` form. A limit of type `double?` or `float?` that is `null` is absent.

**Result:** The two acceptance limits, `(A_L, A_U)`. It is a tuple.

**Errors:** `lower` is NaN or not below `upper`, `u` is not valid, `minProbability` is outside 0 to 1, or no measured value reaches the probability. The method throws a `GumException` with the kind `InvalidInput`.

### `GuardBandSimple`

**In plain words:** Gives the width of a guard band as a multiple of the expanded uncertainty.

```csharp
double GuardBandSimple(double expandedUncertainty, double multiplier)
```

**Inputs:**
- `ExpandedUncertainty`: finite and at least 0, in the unit of the measurand.
- `multiplier`: finite, with no unit. A negative value relaxes the acceptance.

Each method has a `double` form and a `float` form.

**Result:** The width `w = multiplier * expandedUncertainty`.

**Errors:** `ExpandedUncertainty` is negative or not finite, or `multiplier` is not finite. The method throws a `GumException` with the kind `InvalidInput`.

### `AcceptanceLimitsGuarded`

**In plain words:** Moves each tolerance limit inward by a guard band width.

```csharp
(double, double) AcceptanceLimitsGuarded(double lower, double upper, double w)
```

**Inputs:**
- `lower`, `upper`: the tolerance limits.
- `w`: the guard band width, finite, in the unit of the limits. Negative widens the interval.

Each method has a `double` form and a `float` form. A limit of type `double?` or `float?` that is `null` is absent.

**Result:** The pair `(lower + w, upper - w)`. It is a tuple.

**Errors:** `lower` is NaN or not below `upper`, `w` is not finite, or `w` is so large that no interval is left. The method throws a `GumException` with the kind `InvalidInput`.

### `ConformityDecision`

**In plain words:** Says accept or reject for a measured value by a chosen rule, and gives the conformity probability.

```csharp
(Decision Decision, double Probability) ConformityDecision(double y, double u, double? lower, double? upper, ConformityRule rule, double parameter)
```

**Inputs:**
- `y`, `u`, `lower`, `upper`: as in `ConformityProbability`, with the normal distribution.
- `rule`: `ConformityRule.SimpleAcceptance`, `ConformityRule.GuardBand` or `ConformityRule.MinProbability`.
- `parameter`: the width `w` for the guard band, or the probability `p` for the minimum probability. The simple rule does not use it.

Each method has a `double` form and a `float` form. A limit of type `double?` or `float?` that is `null` is absent.

**Result:** A tuple of `Decision` (`Decision.Accept` or `Decision.Reject`) and `Probability`.

**Errors:** An input of `ConformityProbability` is not valid, `w` is not finite, or `p` is outside 0 to 1. The method throws a `GumException` with the kind `InvalidInput`.

### `MeasurementCapabilityIndex`

**In plain words:** Gives the tolerance width divided by four standard uncertainties.

```csharp
double MeasurementCapabilityIndex(double lower, double upper, double u)
```

**Inputs:**
- `lower`, `upper`: finite tolerance limits, `lower` below `upper`.
- `u`: the standard uncertainty. It must be finite and greater than 0.

Each method has a `double` form and a `float` form. A limit of type `double?` or `float?` that is `null` is absent.

**Result:** `(upper - lower) / (4 u)`, with no unit.

**Errors:** A limit is not finite, `lower` is not below `upper`, or `u` is not valid. The method throws a `GumException` with the kind `InvalidInput`.

### `TestUncertaintyRatio`

**In plain words:** Gives the tolerance width divided by two expanded uncertainties.

```csharp
double TestUncertaintyRatio(double lower, double upper, double expandedUncertainty)
```

**Inputs:**
- `lower`, `upper`: finite tolerance limits, `lower` below `upper`.
- `ExpandedUncertainty`: finite and greater than 0.

Each method has a `double` form and a `float` form. A limit of type `double?` or `float?` that is `null` is absent.

**Result:** `(upper - lower) / (2 U)`, with no unit.

**Errors:** A limit is not finite, `lower` is not below `upper`, or `ExpandedUncertainty` is not valid. The method throws a `GumException` with the kind `InvalidInput`.

### `ConsumerRisk`

**In plain words:** Gives the chance that an item is out of tolerance and still accepted.

```csharp
double ConsumerRisk(double y0, double u0, double? lower, double? upper, double? aLower, double? aUpper, double uM)
```

**Inputs:**
- `y0`, `u0`: the mean and standard deviation of the true values of the items (the prior). `u0` must be greater than 0.
- `lower`, `upper`: the tolerance limits.
- `aLower`, `aUpper`: the acceptance limits, `aLower` not above `aUpper`.
- `uM`: the standard uncertainty of the measurement. It must be greater than 0.

Each method has a `double` form and a `float` form. A limit of type `double?` or `float?` that is `null` is absent.

**Result:** The probability, from 0 to 1.

**Errors:** An input is not valid, or `uM` is so small against `u0` that more than two million panels are needed. The method throws a `GumException` with the kind `InvalidInput`.

### `ProducerRisk`

**In plain words:** Gives the chance that an item is in tolerance and still rejected.

```csharp
double ProducerRisk(double y0, double u0, double? lower, double? upper, double? aLower, double? aUpper, double uM)
```

**Inputs:**
- `y0`, `u0`: the mean and standard deviation of the true values of the items (the prior). `u0` must be greater than 0.
- `lower`, `upper`: the tolerance limits.
- `aLower`, `aUpper`: the acceptance limits, `aLower` not above `aUpper`.
- `uM`: the standard uncertainty of the measurement. It must be greater than 0.

Each method has a `double` form and a `float` form. A limit of type `double?` or `float?` that is `null` is absent.

**Result:** The probability, from 0 to 1.

**Errors:** The same as for `ConsumerRisk`: An input is not valid, or `uM` is so small against `u0` that more than two million panels are needed. The method throws a `GumException` with the kind `InvalidInput`.

### `EnNumber`

**In plain words:** Tells you how far a laboratory result is from a reference, in units of their combined expanded uncertainty.

```csharp
double EnNumber(double x, double expandedUX, double xRef, double expandedURef)
```

**Inputs:**
- `x`, `xRef`: the result and the reference, in one unit. Finite.
- `expandedUX`, `expandedURef`: their expanded uncertainties, in the same unit. Each must be finite and not negative.

Each method has a `double` form and a `float` form.

**Result:** The En number, with no unit.

**Errors:** an input is not finite, an uncertainty is negative, or both uncertainties are 0. The method throws a `GumException` with the kind `InvalidInput`.

### `ZetaScore`

**In plain words:** Tells you how far a result is from a reference, in units of their combined standard uncertainty.

```csharp
double ZetaScore(double x, double uX, double xRef, double uRef)
```

**Inputs:**
- `x`, `xRef`: the result and the reference, in one unit.
- `uX`, `uRef`: their standard uncertainties, in the same unit. Each must be finite and not negative.

Each method has a `double` form and a `float` form.

**Result:** The zeta score, with no unit.

**Errors:** an input is not finite, an uncertainty is negative, or both are 0. The method throws a `GumException` with the kind `InvalidInput`.

### `ZScore`

**In plain words:** Tells you how far a result is from the assigned value, in units of the standard deviation for proficiency assessment.

```csharp
double ZScore(double x, double assigned, double sigmaPt)
```

**Inputs:**
- `x`, `assigned`: the result and the assigned value, in one unit.
- `sigmaPt`: the standard deviation for proficiency assessment, in the same unit. It must be greater than 0.

Each method has a `double` form and a `float` form.

**Result:** The z score, with no unit.

**Errors:** an input is not finite or `sigmaPt` is not greater than 0. The method throws a `GumException` with the kind `InvalidInput`.

### `ZPrimeScore`

**In plain words:** Tells you how far a result is from the assigned value, when the assigned value has its own uncertainty.

```csharp
double ZPrimeScore(double x, double assigned, double sigmaPt, double uAssigned)
```

**Inputs:**
- `x`, `assigned`: the result and the assigned value, in one unit.
- `sigmaPt`: greater than 0, in the same unit.
- `uAssigned`: the standard uncertainty of the assigned value. Each must be finite and not negative.

Each method has a `double` form and a `float` form.

**Result:** The z' score, with no unit.

**Errors:** an input is not finite, `sigmaPt` is not greater than 0, or `uAssigned` is negative. The method throws a `GumException` with the kind `InvalidInput`.

### `ScoreClass`

**In plain words:** It was meant to tell you if a score is satisfactory, questionable or unsatisfactory. Compare the score with your own limits.

```csharp
ScoreRating ScoreClass(double score, ScoreKind kind)
```

**Inputs:**
- `score`: the score, with no unit.
- `kind`: `ScoreKind.En`, `ScoreKind.Zeta`, `ScoreKind.Z` or `ScoreKind.ZPrime`.

Each method has a `double` form and a `float` form.

**Result:** `ScoreRating.Satisfactory`, `ScoreRating.Questionable` or `ScoreRating.Unsatisfactory`.

**Errors:** the score is not finite. The method throws a `GumException` with the kind `InvalidInput`.

### `DegreeOfEquivalence`

**In plain words:** Tells you the difference between a result and a reference, with its uncertainty.

```csharp
(double, double, double) DegreeOfEquivalence(double x, double uX, double xRef, double uRef, double covariance)
```

**Inputs:**
- `x`, `xRef`: in one unit.
- `uX`, `uRef`: standard uncertainties. Each must be finite and not negative.
- `covariance`: in the square of that unit. Finite.

Each method has a `double` form and a `float` form.

**Result:** The difference, its standard uncertainty and its expanded uncertainty (k = 2). It is a tuple.

**Errors:** an input is not finite, an uncertainty is negative, or the variance of the difference is negative. The method throws a `GumException` with the kind `InvalidInput`.

### `PairwiseDegreeOfEquivalence`

**In plain words:** Tells you the difference between two independent results, with its uncertainty.

```csharp
(double, double, double) PairwiseDegreeOfEquivalence(double xI, double uI, double xJ, double uJ)
```

**Inputs:**
- `xI`, `xJ`: in one unit.
- `uI`, `uJ`: standard uncertainties. Each must be finite and not negative.

Each method has a `double` form and a `float` form.

**Result:** The difference, its standard uncertainty and its expanded uncertainty (k = 2). It is a tuple.

**Errors:** an input is not finite or an uncertainty is negative. The method throws a `GumException` with the kind `InvalidInput`.

### `DegreeOfEquivalenceToWeightedMean`

**In plain words:** Tells you how far result number `i` is from the weighted mean of all results.

```csharp
(double, double, double) DegreeOfEquivalenceToWeightedMean(ReadOnlySpan<double> values, ReadOnlySpan<double> uncertainties, int i)
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.
- `i`: the zero-based index of the result.

Each method has a `double` form and a `float` form.

**Result:** The difference, its standard uncertainty and its expanded uncertainty (k = 2). It is a tuple.

**Errors:** a list is too short or has the wrong length, a value is not valid, or `i` is out of range. The method throws a `GumException` with the kind `InvalidInput`.

### `ConsistencyChiSquare`

**In plain words:** Tells you if several results agree within their uncertainties.

```csharp
(double, double, double) ConsistencyChiSquare(ReadOnlySpan<double> values, ReadOnlySpan<double> uncertainties)
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.

Each method has a `double` form and a `float` form.

**Result:** The chi-square value, the degrees of freedom (n - 1) and the upper tail probability. It is a tuple.

**Errors:** a list is too short or has the wrong length, or a value is not valid. The method throws a `GumException` with the kind `InvalidInput`.

### `ConsensusDersimonianLaird`

**In plain words:** Gives a consensus value of several results that disagree, with a dark uncertainty that covers the disagreement.

```csharp
(double, double, double) ConsensusDersimonianLaird(ReadOnlySpan<double> values, ReadOnlySpan<double> uncertainties)
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.

Each method has a `double` form and a `float` form.

**Result:** The mean, its standard uncertainty and the dark variance `tau2` (the square of the unit). It is a tuple.

**Errors:** a list is too short or has the wrong length, or a value is not valid. The method throws a `GumException` with the kind `InvalidInput`.

### `ConsensusMandelPaule`

**In plain words:** Gives a consensus value of several results that disagree, with a dark uncertainty found by the Mandel-Paule method.

```csharp
(double, double, double) ConsensusMandelPaule(ReadOnlySpan<double> values, ReadOnlySpan<double> uncertainties)
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.

Each method has a `double` form and a `float` form.

**Result:** The mean, its standard uncertainty and the dark variance `tau2` (the square of the unit). It is a tuple.

**Errors:** a list is too short or has the wrong length, a value is not valid, or no bracket of the root is found. The method throws a `GumException` with the kind `InvalidInput`.

## Functions of the C library with no method

- `rm_gum_error_kind`: the C# exception carries the error kind as an `ErrorKind` value, so no call is needed.
- `rm_gum_error_kind_name`: the C# exception carries the error kind as an `ErrorKind` value, so no name lookup is needed.
- `rm_gum_uniform_open_f32`: a C# method with another name or form replaces it.

## Release notes

- 0.1.2: first C# release. It has a method for each function of the C library except those listed above, an `ErrorKind` enum, a loader with `RICEMATH_GUM_LIB`, and tests that replay the results of the Rust library.

## Help

The source is at <https://github.com/ricemath/ricemath-gum/tree/main/csharp> . Report a problem at <https://github.com/ricemath/ricemath-gum/issues>.

## Conformity and comparison

`Gum.ConformityProbability`, `Gum.ConformityDecision`, `Gum.EnNumber`, `Gum.ZetaScore`, `Gum.DegreeOfEquivalence`,
`Gum.ConsensusDersimonianLaird` and the other functions of the C library page are methods of `Gum`, for `double` and `float`.
An absent limit is `null`. The rule is `Gum.ConformityRule`, the score kind is `Gum.ScoreKind`, the class is `Gum.ScoreRating`.
A function with several results returns a tuple. Example: `Gum.EnNumber(1.0, 2.0, 0.0, 2.0)` is 0.35355339.
A rejected input throws `GumException` with the kind `InvalidInput`.

Example for the groups of limits, capability, scores and consensus (the values come from the examples of the function list):

```csharp
using RiceMath.Gum;

double w = Gum.GuardBandSimple(0.5, 1.0);
var (lo, up) = Gum.AcceptanceLimitsGuarded(-2.0, 2.0, 0.5);
Console.WriteLine($"{w} {lo} {up}");
Console.WriteLine(Gum.MeasurementCapabilityIndex(-2.0, 2.0, 0.5));
Console.WriteLine(Gum.TestUncertaintyRatio(-2.0, 2.0, 0.5));
Console.WriteLine(Gum.ZScore(12.0, 10.0, 0.5));
var (mean, u, tau2) = Gum.ConsensusDersimonianLaird(new[] { 10.0, 12.0, 11.0 }, new[] { 0.5, 0.5, 0.5 });
Console.WriteLine($"{mean:F4} {u:F4} {tau2:F4}");
```

Output:

```text
0.5 -1.5 1.5
2
4
4
11.0000 0.5774 0.7500
```

## Technical notes



---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
