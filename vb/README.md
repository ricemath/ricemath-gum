# ricemath-gum for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-gum/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-gum/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-gum/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-gum/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-gum/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-gum/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-gum/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-gum/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-gum/blob/main/vb/README.md)

Visual Basic calls the assembly `RiceMath.Gum`. It is the C# library of `ricemath-gum`; there is no second library for Visual Basic.
This page is for VB.NET with .NET 10 or newer. VBA in Office is not covered: for Excel, see the page [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md).

Every measurement is a little wrong. A ruler, a scale or a sensor never gives the exact value.
This library tells you how wrong a result can be.
You give it the size of the small errors in each measured value and the rule that turns them into a result.
It gives back one number: how far the result can be from the true value.
It follows the GUM, the Guide to the Expression of Uncertainty in Measurement, and its Monte Carlo supplement.

## Install

The package is not on a package index yet. Build it from the source. Use a copy of this repository.

1. Build the C library: `cargo build --release -p ricemath-gum-capi`. The library file is in `target/release/`.
2. Put a project reference to `csharp/src/RiceMath.Gum.csproj` in your Visual Basic project file:

```text
<ItemGroup>
  <ProjectReference Include="path/to/csharp/src/RiceMath.Gum.csproj" />
</ItemGroup>
```

3. Set the environment variable `RICEMATH_GUM_LIB` to the path of the C library, for example `target/release/libricemath_gum_capi.so`.

When the library is not found, the exception names `RICEMATH_GUM_LIB` and the file that it expected.
Use `Option Strict On` and `Option Explicit On`, as the project of the tests does.

## Example

```vb
Imports System
Imports RiceMath.Gum

Module Program
    Sub Main()
        Dim uc As Double = Gum.CombinedStandardUncertainty({3.0, 4.0}, {1.0, 1.0})
        Console.WriteLine("Combined standard uncertainty: " & uc)
        Try
            Gum.CoverageFactor(1.5, 10)
        Catch e As GumException
            Console.WriteLine(e.Message)
            Console.WriteLine(e.Kind.ToString())
        End Try
    End Sub
End Module
```

Output:

```text
Combined standard uncertainty: 5
InvalidInput: p: must be finite and strictly between 0 and 1 (argument 0)
InvalidInput
```

## How to read an error

A call that the C library rejects throws one `GumException`. It never returns an error code.
Catch it with `Catch e As GumException`. The property `Kind` is an `ErrorKind` value: `InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic` or `UnknownError`.
The property `Field` is the name of the bad input, `Position` is its place and `Reason` tells why it is bad. The message joins them.

## How to read a result with a standard deviation

`McSummary` and the Monte Carlo functions give a `McSummary` value. `Mean` is the best value. `StandardUncertainty` is the standard deviation of the result:
the size of the doubt. `SymmetricLow` and `SymmetricHigh` are the ends of the interval that holds the given part of the results, with the same distance on each side of the mean.
`ShortestLow` and `ShortestHigh` are the ends of the shortest interval with the same part.
`MonteCarloAdaptive` also gives `Trials`, `Batches` and `NumericalTolerance`: how many trials ran and how close the numbers are to the true value.
A function with a `Single` form has a second overload with `Single` numbers.

## Functions

Each function is a static method of the class `Gum`. A table with one line for each function follows, then one section for each function.
Each section links to the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md), where the inputs, the unit and the result are written.
A parameter of the type `ReadOnlySpan(Of Double)` takes an array in most calls. When the compiler refuses an array, pass `New Double() {3.0, 4.0}.AsSpan()`.

<!-- functions: start -->

| Function | What it does |
|---|---|
| [`CombinedStandardUncertainty`](#combinedstandarduncertainty) | Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. |
| [`CombinedStandardUncertaintyCorrelated`](#combinedstandarduncertaintycorrelated) | Tells you how uncertain a result is when some inputs are linked to each other. |
| [`CombinedStandardUncertaintyCovariance`](#combinedstandarduncertaintycovariance) | Tells you how uncertain a result is when you know the covariance table of the inputs. |
| [`OutputCovariance`](#outputcovariance) | Tells you how several results vary together, when you know how each result changes with each input and how the inputs vary together. |
| [`OutputCorrelation`](#outputcorrelation) | Turns a covariance matrix of results into a correlation matrix, so you can see how strongly the results are linked. |
| [`SensitivityCoefficients`](#sensitivitycoefficients) | Tells you how much the result changes when you change one input a little. |
| [`MixedDerivatives`](#mixedderivatives) | Tells you how the result changes when you change two inputs together. |
| [`SecondOrderStandardUncertainty`](#secondorderstandarduncertainty) | Tells you how uncertain a result is when the model bends a lot. |
| [`EffectiveDegreesOfFreedom`](#effectivedegreesoffreedom) | Tells you how much data supports the final uncertainty. |
| [`TypeBDegreesOfFreedom`](#typebdegreesoffreedom) | Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. |
| [`TypeAEvaluation`](#typeaevaluation) | Finds the best value and its uncertainty from repeated measurements of the same thing. |
| [`TypeACovarianceOfMeans`](#typeacovarianceofmeans) | Tells you how the means of two series of paired observations vary together. |
| [`TypeACorrelation`](#typeacorrelation) | Tells you how strongly two series of paired observations are linked, as a number from -1 to 1. |
| [`TypeBRectangular`](#typebrectangular) | Turns the limits of a value into a standard uncertainty when every value between the limits is equally likely. |
| [`TypeBTriangular`](#typebtriangular) | Turns the limits of a value into a standard uncertainty when values near the centre are more likely than values near the limits. |
| [`TypeBArcsine`](#typebarcsine) | Turns the limits of a value into a standard uncertainty when the value swings between the limits and is most often near them. |
| [`TypeBTrapezoidal`](#typebtrapezoidal) | Turns the limits of a value into a standard uncertainty when the distribution is a trapezoid: flat in the middle and sloped at the ends. |
| [`TypeBCurvilinearTrapezoidal`](#typebcurvilineartrapezoidal) | Turns the limits of a value into a standard uncertainty when the limits themselves are not exact, as for a volume that depends on temperature. |
| [`NormalCdf`](#normalcdf) | Tells you how likely it is that a normal value is at or below a given number. |
| [`NormalQuantile`](#normalquantile) | Tells you which value has a given share of the normal values below it. |
| [`StudentTCdf`](#studenttcdf) | Tells you how likely it is that a Student t value is at or below a given number. |
| [`StudentTQuantile`](#studenttquantile) | Tells you which Student t value has a given share of the values below it. |
| [`CoverageFactor`](#coveragefactor) | Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. |
| [`ExpandedUncertainty`](#expandeduncertainty) | Tells you the wide range around your result that holds the true value with the chance you want. |
| [`CoverageProbability`](#coverageprobability) | Tells you how likely it is that the true value is inside a range of a given width. |
| [`CoverageFactorTrapezoidal`](#coveragefactortrapezoidal) | Gives the coverage factor for an input that follows a symmetric trapezoid distribution. |
| [`CoverageProbabilityTrapezoidal`](#coverageprobabilitytrapezoidal) | Tells you how likely a value of a symmetric trapezoid distribution is to fall within a given number of standard deviations of the centre. |
| [`CoverageFactorArcsine`](#coveragefactorarcsine) | Gives the coverage factor for an input that follows an arcsine (U-shaped) distribution, for example a value that swings between two limits. |
| [`CoverageRegionProbability`](#coverageregionprobability) | Tells you how likely the true values of several outputs are to be inside a round region around the estimate, when the outputs follow a normal distribution. |
| [`CoverageRegionFactor`](#coverageregionfactor) | Gives the radius of the round region that holds a chosen share of the likely values of several outputs. |
| [`UncertaintyBudget`](#uncertaintybudget) | Does the whole job in one call. |
| [`UncertaintyContributions`](#uncertaintycontributions) | Tells you how much each input adds to the combined uncertainty, in the unit of the result. |
| [`ContributionShares`](#contributionshares) | Tells you what share of the total variance each input causes, so you can see which input to improve first. |
| [`RelativeUncertaintyPowerModel`](#relativeuncertaintypowermodel) | Gives the relative uncertainty of a result that is a product of inputs, each raised to a power. |
| [`UniformOpen`](#uniformopen) | Turns random bits into a random number between 0 and 1. |
| [`Sample`](#sample) | Draws one random value from a distribution that you describe. |
| [`McMultivariateSummary`](#mcmultivariatesummary) | Finds the mean and the covariance of several outputs from the trials of a Monte Carlo run. |
| [`McCoverageRegionFactor`](#mccoverageregionfactor) | Finds the radius of the region that holds a chosen share of the Monte Carlo trials of several outputs. |
| [`MonteCarloFixed`](#montecarlofixed) | Finds the uncertainty of a result by trying a fixed number of random inputs. |
| [`MonteCarloFixedCorrelated`](#montecarlofixedcorrelated) | Runs a Monte Carlo simulation for inputs that are linked, and gives the mean, the uncertainty and a coverage interval of the result. |
| [`MonteCarloAdaptive`](#montecarloadaptive) | Finds the uncertainty by trying batches of random inputs until the answer is stable. |
| [`McSummary`](#mcsummary) | Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. |
| [`GumValidation`](#gumvalidation) | Checks a result of the GUM method against the Monte Carlo result, and tells you the difference between the two ranges. |
| [`ConformityProbability`](#conformityprobability) | Tells you how likely it is that the true value is inside a tolerance, given a measured value and its standard uncertainty. |
| [`NonconformanceProbability`](#nonconformanceprobability) | Tells you how likely it is that the true value is outside a tolerance. |
| [`AcceptanceLimits`](#acceptancelimits) | Gives the range of measured values for which the conformity probability is at least a chosen value. |
| [`GuardBandSimple`](#guardbandsimple) | Gives the width of a guard band as a multiple of the expanded uncertainty. |
| [`AcceptanceLimitsGuarded`](#acceptancelimitsguarded) | Moves each tolerance limit inward by a guard band width. |
| [`ConformityDecision`](#conformitydecision) | Says accept or reject for a measured value by a chosen rule, and gives the conformity probability. |
| [`MeasurementCapabilityIndex`](#measurementcapabilityindex) | Gives the tolerance width divided by four standard uncertainties. |
| [`TestUncertaintyRatio`](#testuncertaintyratio) | Gives the tolerance width divided by two expanded uncertainties. |
| [`ConsumerRisk`](#consumerrisk) | Gives the chance that an item is out of tolerance and still accepted. |
| [`ProducerRisk`](#producerrisk) | Gives the chance that an item is in tolerance and still rejected. |
| [`EnNumber`](#ennumber) | Tells you how far a laboratory result is from a reference, in units of their combined expanded uncertainty. |
| [`ZetaScore`](#zetascore) | Tells you how far a result is from a reference, in units of their combined standard uncertainty. |
| [`ZScore`](#zscore) | Tells you how far a result is from the assigned value, in units of the standard deviation for proficiency assessment. |
| [`ZPrimeScore`](#zprimescore) | Tells you how far a result is from the assigned value, when the assigned value has its own uncertainty. |
| [`ScoreClass`](#scoreclass) | It was meant to tell you if a score is satisfactory, questionable or unsatisfactory. |
| [`DegreeOfEquivalence`](#degreeofequivalence) | Tells you the difference between a result and a reference, with its uncertainty. |
| [`PairwiseDegreeOfEquivalence`](#pairwisedegreeofequivalence) | Tells you the difference between two independent results, with its uncertainty. |
| [`DegreeOfEquivalenceToWeightedMean`](#degreeofequivalencetoweightedmean) | Tells you how far result number `i` is from the weighted mean of all results. |
| [`ConsistencyChiSquare`](#consistencychisquare) | Tells you if several results agree within their uncertainties. |
| [`ConsensusDersimonianLaird`](#consensusdersimonianlaird) | Gives a consensus value of several results that disagree, with a dark uncertainty that covers the disagreement. |
| [`ConsensusMandelPaule`](#consensusmandelpaule) | Gives a consensus value of several results that disagree, with a dark uncertainty found by the Mandel-Paule method. |

### `CombinedStandardUncertainty`

**In plain words:** Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. Use it when the inputs are not linked to each other.

Call: `Gum.CombinedStandardUncertainty(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `CombinedStandardUncertaintyCorrelated`

**In plain words:** Tells you how uncertain a result is when some inputs are linked to each other. You give the strength of each link as a correlation number.

Call: `Gum.CombinedStandardUncertaintyCorrelated(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `CombinedStandardUncertaintyCovariance`

**In plain words:** Tells you how uncertain a result is when you know the covariance table of the inputs. Use it when you have covariances and not correlations.

Call: `Gum.CombinedStandardUncertaintyCovariance(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `OutputCovariance`

**In plain words:** Tells you how several results vary together, when you know how each result changes with each input and how the inputs vary together.

Call: `Gum.OutputCovariance(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `OutputCorrelation`

**In plain words:** Turns a covariance matrix of results into a correlation matrix, so you can see how strongly the results are linked.

Call: `Gum.OutputCorrelation(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `SensitivityCoefficients`

**In plain words:** Tells you how much the result changes when you change one input a little. It does this for every input, and it also gives you the result itself. You write the model one time and the library does the rest.

Call: `Gum.SensitivityCoefficients(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `MixedDerivatives`

**In plain words:** Tells you how the result changes when you change two inputs together. You need it when the first-order sensitivities are not enough.

Call: `Gum.MixedDerivatives(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `SecondOrderStandardUncertainty`

**In plain words:** Tells you how uncertain a result is when the model bends a lot. The simple method can be too small then. Use this one when the inputs are independent and follow the normal distribution.

Call: `Gum.SecondOrderStandardUncertainty(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `EffectiveDegreesOfFreedom`

**In plain words:** Tells you how much data supports the final uncertainty. You need it to choose the right coverage factor when some inputs come from few measurements.

Call: `Gum.EffectiveDegreesOfFreedom(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `TypeBDegreesOfFreedom`

**In plain words:** Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. You say how sure you are of that uncertainty.

Call: `Gum.TypeBDegreesOfFreedom(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `TypeAEvaluation`

**In plain words:** Finds the best value and its uncertainty from repeated measurements of the same thing.

Call: `Gum.TypeAEvaluation(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `TypeACovarianceOfMeans`

**In plain words:** Tells you how the means of two series of paired observations vary together.

Call: `Gum.TypeACovarianceOfMeans(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `TypeACorrelation`

**In plain words:** Tells you how strongly two series of paired observations are linked, as a number from -1 to 1.

Call: `Gum.TypeACorrelation(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `TypeBRectangular`

**In plain words:** Turns the limits of a value into a standard uncertainty when every value between the limits is equally likely.

Call: `Gum.TypeBRectangular(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `TypeBTriangular`

**In plain words:** Turns the limits of a value into a standard uncertainty when values near the centre are more likely than values near the limits.

Call: `Gum.TypeBTriangular(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `TypeBArcsine`

**In plain words:** Turns the limits of a value into a standard uncertainty when the value swings between the limits and is most often near them.

Call: `Gum.TypeBArcsine(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `TypeBTrapezoidal`

**In plain words:** Turns the limits of a value into a standard uncertainty when the distribution is a trapezoid: flat in the middle and sloped at the ends.

Call: `Gum.TypeBTrapezoidal(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `TypeBCurvilinearTrapezoidal`

**In plain words:** Turns the limits of a value into a standard uncertainty when the limits themselves are not exact, as for a volume that depends on temperature.

Call: `Gum.TypeBCurvilinearTrapezoidal(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `NormalCdf`

**In plain words:** Tells you how likely it is that a normal value is at or below a given number. The number is counted in standard deviations from the mean.

Call: `Gum.NormalCdf(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `NormalQuantile`

**In plain words:** Tells you which value has a given share of the normal values below it. It is the opposite of `normal_cdf`.

Call: `Gum.NormalQuantile(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `StudentTCdf`

**In plain words:** Tells you how likely it is that a Student t value is at or below a given number. Use it when you have little data.

Call: `Gum.StudentTCdf(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `StudentTQuantile`

**In plain words:** Tells you which Student t value has a given share of the values below it. It is the opposite of `student_t_cdf`.

Call: `Gum.StudentTQuantile(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `CoverageFactor`

**In plain words:** Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. Use 0.95 for the usual range of 95 in 100.

Call: `Gum.CoverageFactor(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `ExpandedUncertainty`

**In plain words:** Tells you the wide range around your result that holds the true value with the chance you want. It is the number that you report with a result.

Call: `Gum.ExpandedUncertainty(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `CoverageProbability`

**In plain words:** Tells you how likely it is that the true value is inside a range of a given width. It is the opposite of `coverage_factor`.

Call: `Gum.CoverageProbability(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `CoverageFactorTrapezoidal`

**In plain words:** Gives the coverage factor for an input that follows a symmetric trapezoid distribution. Use it when the limits of the input are known but its shape is not a bell.

Call: `Gum.CoverageFactorTrapezoidal(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `CoverageProbabilityTrapezoidal`

**In plain words:** Tells you how likely a value of a symmetric trapezoid distribution is to fall within a given number of standard deviations of the centre.

Call: `Gum.CoverageProbabilityTrapezoidal(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `CoverageFactorArcsine`

**In plain words:** Gives the coverage factor for an input that follows an arcsine (U-shaped) distribution, for example a value that swings between two limits.

Call: `Gum.CoverageFactorArcsine(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `CoverageRegionProbability`

**In plain words:** Tells you how likely the true values of several outputs are to be inside a round region around the estimate, when the outputs follow a normal distribution.

Call: `Gum.CoverageRegionProbability(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `CoverageRegionFactor`

**In plain words:** Gives the radius of the round region that holds a chosen share of the likely values of several outputs.

Call: `Gum.CoverageRegionFactor(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `UncertaintyBudget`

**In plain words:** Does the whole job in one call. It finds the result, its uncertainty and the range to report. Use it when you want one answer and not each step.

Call: `Gum.UncertaintyBudget(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `UncertaintyContributions`

**In plain words:** Tells you how much each input adds to the combined uncertainty, in the unit of the result.

Call: `Gum.UncertaintyContributions(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `ContributionShares`

**In plain words:** Tells you what share of the total variance each input causes, so you can see which input to improve first.

Call: `Gum.ContributionShares(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `RelativeUncertaintyPowerModel`

**In plain words:** Gives the relative uncertainty of a result that is a product of inputs, each raised to a power. Use it for rules such as area = length times width.

Call: `Gum.RelativeUncertaintyPowerModel(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `UniformOpen`

**In plain words:** Turns random bits into a random number between 0 and 1. The number is never exactly 0 and never exactly 1.

Call: `Gum.UniformOpen(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `Sample`

**In plain words:** Draws one random value from a distribution that you describe. Use it to try one possible value of an input.

Call: `Gum.Sample(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `McMultivariateSummary`

**In plain words:** Finds the mean and the covariance of several outputs from the trials of a Monte Carlo run.

Call: `Gum.McMultivariateSummary(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `McCoverageRegionFactor`

**In plain words:** Finds the radius of the region that holds a chosen share of the Monte Carlo trials of several outputs.

Call: `Gum.McCoverageRegionFactor(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `MonteCarloFixed`

**In plain words:** Finds the uncertainty of a result by trying a fixed number of random inputs. Use it when the simple method does not fit your model.

Call: `Gum.MonteCarloFixed(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `MonteCarloFixedCorrelated`

**In plain words:** Runs a Monte Carlo simulation for inputs that are linked, and gives the mean, the uncertainty and a coverage interval of the result.

Call: `Gum.MonteCarloFixedCorrelated(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `MonteCarloAdaptive`

**In plain words:** Finds the uncertainty by trying batches of random inputs until the answer is stable. Use it when you do not know how many trials you need.

Call: `Gum.MonteCarloAdaptive(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `McSummary`

**In plain words:** Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. Use it when you ran the trials yourself.

Call: `Gum.McSummary(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `GumValidation`

**In plain words:** Checks a result of the GUM method against the Monte Carlo result, and tells you the difference between the two ranges.

Call: `Gum.GumValidation(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `ConformityProbability`

**In plain words:** Tells you how likely it is that the true value is inside a tolerance, given a measured value and its standard uncertainty.

Call: `Gum.ConformityProbability(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `NonconformanceProbability`

**In plain words:** Tells you how likely it is that the true value is outside a tolerance.

Call: `Gum.NonconformanceProbability(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `AcceptanceLimits`

**In plain words:** Gives the range of measured values for which the conformity probability is at least a chosen value.

Call: `Gum.AcceptanceLimits(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `GuardBandSimple`

**In plain words:** Gives the width of a guard band as a multiple of the expanded uncertainty.

Call: `Gum.GuardBandSimple(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `AcceptanceLimitsGuarded`

**In plain words:** Moves each tolerance limit inward by a guard band width.

Call: `Gum.AcceptanceLimitsGuarded(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `ConformityDecision`

**In plain words:** Says accept or reject for a measured value by a chosen rule, and gives the conformity probability.

Call: `Gum.ConformityDecision(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `MeasurementCapabilityIndex`

**In plain words:** Gives the tolerance width divided by four standard uncertainties.

Call: `Gum.MeasurementCapabilityIndex(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `TestUncertaintyRatio`

**In plain words:** Gives the tolerance width divided by two expanded uncertainties.

Call: `Gum.TestUncertaintyRatio(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `ConsumerRisk`

**In plain words:** Gives the chance that an item is out of tolerance and still accepted.

Call: `Gum.ConsumerRisk(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `ProducerRisk`

**In plain words:** Gives the chance that an item is in tolerance and still rejected.

Call: `Gum.ProducerRisk(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `EnNumber`

**In plain words:** Tells you how far a laboratory result is from a reference, in units of their combined expanded uncertainty.

Call: `Gum.EnNumber(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `ZetaScore`

**In plain words:** Tells you how far a result is from a reference, in units of their combined standard uncertainty.

Call: `Gum.ZetaScore(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `ZScore`

**In plain words:** Tells you how far a result is from the assigned value, in units of the standard deviation for proficiency assessment.

Call: `Gum.ZScore(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `ZPrimeScore`

**In plain words:** Tells you how far a result is from the assigned value, when the assigned value has its own uncertainty.

Call: `Gum.ZPrimeScore(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `ScoreClass`

**In plain words:** It was meant to tell you if a score is satisfactory, questionable or unsatisfactory. Compare the score with your own limits.

Call: `Gum.ScoreClass(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `DegreeOfEquivalence`

**In plain words:** Tells you the difference between a result and a reference, with its uncertainty.

Call: `Gum.DegreeOfEquivalence(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `PairwiseDegreeOfEquivalence`

**In plain words:** Tells you the difference between two independent results, with its uncertainty.

Call: `Gum.PairwiseDegreeOfEquivalence(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `DegreeOfEquivalenceToWeightedMean`

**In plain words:** Tells you how far result number `i` is from the weighted mean of all results.

Call: `Gum.DegreeOfEquivalenceToWeightedMean(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `ConsistencyChiSquare`

**In plain words:** Tells you if several results agree within their uncertainties.

Call: `Gum.ConsistencyChiSquare(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `ConsensusDersimonianLaird`

**In plain words:** Gives a consensus value of several results that disagree, with a dark uncertainty that covers the disagreement.

Call: `Gum.ConsensusDersimonianLaird(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

### `ConsensusMandelPaule`

**In plain words:** Gives a consensus value of several results that disagree, with a dark uncertainty found by the Mandel-Paule method.

Call: `Gum.ConsensusMandelPaule(...)`. The inputs, the unit and the result are those of the same function on the page [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md).

<!-- functions: end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
