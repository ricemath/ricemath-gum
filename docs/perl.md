# Math::RiceMath::Gum, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-gum/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-gum/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-gum/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-gum/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-gum/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#vb)

`Math::RiceMath::Gum` is the Perl module of `ricemath-gum`. It is pure Perl. It needs no compiler and no outside module.

Every measurement is a little wrong. A ruler, a scale or a sensor never gives the exact value.
This library tells you how wrong a result can be.
You give it the size of the small errors in each measured value and the rule that turns them into a result.
It gives back one number: how far the result can be from the true value.
For example, you measure a box that is 2 m long and 3 m wide, and each side is wrong by about 0.1 m.
The library tells you how wrong the area of 6 square metres can be.
Laboratories, engineers and scientists use it to report results that other people can trust.
It follows the GUM, the Guide to the Expression of Uncertainty in Measurement, and its Monte Carlo supplement.

## Install

Install the module from CPAN with `cpanm`:

```sh
cpanm Math::RiceMath::Gum
```

The CPAN page is at <https://metacpan.org/pod/Math::RiceMath::Gum>.

To build it from source, use a checkout of this repository:

```sh
git clone https://github.com/ricemath/ricemath-gum.git
cd ricemath-gum
perl perl/examples/example.pl
```

- **Supported versions:** Perl 5.20 or newer, with 64-bit integers. The module uses only Perl core modules. The tests need `Test2::V0`.
- **Platforms:** any platform where Perl runs with 64-bit integers.
- **Use it from another directory:** add the `perl/lib` folder of the checkout to `PERL5LIB`, or run Perl with `-I /path/to/ricemath-gum/perl/lib`.
- **Install a local copy:** in `perl/`, run `perl Makefile.PL INSTALL_BASE=/path/to/local` and `make install`. Then add `/path/to/local/lib/perl5` to `PERL5LIB`.
- **Import line:** `use Math::RiceMath::Gum qw(combined_standard_uncertainty);`. Imports are opt-in: you name each function that you want.

## Quick start

A program that gets a result and catches an error. Run it from the root of the checkout:

```perl
package main;
use strict;
use warnings;
use Carp    qw(croak);
use FindBin qw($Bin);
use lib "$FindBin::Bin/../lib";
use Math::RiceMath::Gum qw(
    combined_standard_uncertainty normal_quantile coverage_factor
    type_b_rectangular type_a_evaluation
);

printf "Combined standard uncertainty: %.6f\n",
    combined_standard_uncertainty( [ 3, 2 ], [ 0.1, 0.2 ] );
printf "Normal quantile at 0.975: %.6f\n",         normal_quantile(0.975);
printf "Coverage factor at p=0.95, nu=10: %.6f\n", coverage_factor( 0.95, 10 );
printf "Rectangular standard uncertainty: %.6f\n", type_b_rectangular(0.3);
my $evaluation = type_a_evaluation( [ 9, 10, 11 ] );
printf "Type A mean: %.6f; standard uncertainty: %.6f\n",
    $evaluation->{mean}, $evaluation->{standard_uncertainty};

my $ok    = eval { normal_quantile(0); 1 };
my $error = $@;
croak 'expected an InvalidInput error'
    if $ok || !ref($error) || !$error->isa('Math::RiceMath::Gum::Error::InvalidInput');
printf "Caught %s for %s\n", $error->kind, $error->name;

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
Combined standard uncertainty: 0.500000
Normal quantile at 0.975: 1.959964
Coverage factor at p=0.95, nu=10: 2.228139
Rectangular standard uncertainty: 0.173205
Type A mean: 10.000000; standard uncertainty: 0.577350
Caught InvalidInput for p
```

A program that reads the fields of an error. Run it with `perl -I perl/lib`:

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(normal_quantile);

my $ok    = eval { normal_quantile(0); 1 };
my $error = $@;
if ( !$ok && ref $error && $error->isa('Math::RiceMath::Gum::Error') ) {
    printf "kind: %s\nname: %s\nreason: %s\nmessage: %s\n", $error->kind, $error->name, $error->reason, $error->message;
}
```

```text
kind: InvalidInput
name: p
reason: must be finite and strictly between 0 and 1
message: invalid input p: must be finite and strictly between 0 and 1
```

## Functions

Arguments are positional. `[]` means an array reference, not a Perl list. A matrix is a flat array, row by row. A buffer must already have its length, and the function writes into it. A function returns a number, or a record (a blessed hash reference), or nothing.

| Function | In plain words |
|---|---|
| [`combined_standard_uncertainty`](#combined_standard_uncertainty) | Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. |
| [`combined_standard_uncertainty_correlated`](#combined_standard_uncertainty_correlated) | Tells you how uncertain a result is when some inputs are linked to each other. |
| [`combined_standard_uncertainty_covariance`](#combined_standard_uncertainty_covariance) | Tells you how uncertain a result is when you know the covariance table of the inputs. |
| [`output_covariance`](#output_covariance) | Tells you how several results vary together, when you know how each result changes with each input and how the inputs vary together. |
| [`output_correlation`](#output_correlation) | Turns a covariance matrix of results into a correlation matrix, so you can see how strongly the results are linked. |
| [`sensitivity_coefficients`](#sensitivity_coefficients) | Tells you how much the result changes when you change one input a little. |
| [`mixed_derivatives`](#mixed_derivatives) | Tells you how the result changes when you change two inputs together. |
| [`second_order_standard_uncertainty`](#second_order_standard_uncertainty) | Tells you how uncertain a result is when the model bends a lot. |
| [`effective_degrees_of_freedom`](#effective_degrees_of_freedom) | Tells you how much data supports the final uncertainty. |
| [`type_b_degrees_of_freedom`](#type_b_degrees_of_freedom) | Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. |
| [`type_a_evaluation`](#type_a_evaluation) | Finds the best value and its uncertainty from repeated measurements of the same thing. |
| [`type_a_covariance_of_means`](#type_a_covariance_of_means) | Tells you how the means of two series of paired observations vary together. |
| [`type_a_correlation`](#type_a_correlation) | Tells you how strongly two series of paired observations are linked, as a number from -1 to 1. |
| [`type_b_rectangular`](#type_b_rectangular) | Turns the limits of a value into a standard uncertainty when every value between the limits is equally likely. |
| [`type_b_triangular`](#type_b_triangular) | Turns the limits of a value into a standard uncertainty when values near the centre are more likely than values near the limits. |
| [`type_b_arcsine`](#type_b_arcsine) | Turns the limits of a value into a standard uncertainty when the value swings between the limits and is most often near them. |
| [`type_b_trapezoidal`](#type_b_trapezoidal) | Turns the limits of a value into a standard uncertainty when the distribution is a trapezoid: flat in the middle and sloped at the ends. |
| [`type_b_curvilinear_trapezoidal`](#type_b_curvilinear_trapezoidal) | Turns the limits of a value into a standard uncertainty when the limits themselves are not exact, as for a volume that depends on temperature. |
| [`normal_cdf`](#normal_cdf) | Tells you how likely it is that a normal value is at or below a given number. |
| [`normal_quantile`](#normal_quantile) | Tells you which value has a given share of the normal values below it. |
| [`student_t_cdf`](#student_t_cdf) | Tells you how likely it is that a Student t value is at or below a given number. |
| [`student_t_quantile`](#student_t_quantile) | Tells you which Student t value has a given share of the values below it. |
| [`coverage_factor`](#coverage_factor) | Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. |
| [`expanded_uncertainty`](#expanded_uncertainty) | Tells you the wide range around your result that holds the true value with the chance you want. |
| [`coverage_probability`](#coverage_probability) | Tells you how likely it is that the true value is inside a range of a given width. |
| [`coverage_factor_trapezoidal`](#coverage_factor_trapezoidal) | Gives the coverage factor for an input that follows a symmetric trapezoid distribution. |
| [`acceptance_limits`](#acceptance_limits) | Gives the acceptance interval for a chosen minimum probability of conformity. |
| [`acceptance_limits_guarded`](#acceptance_limits_guarded) | Gives the acceptance interval that a guard band makes. |
| [`conformity_decision`](#conformity_decision) | Decides whether a measured value conforms, with a rule you choose. |
| [`conformity_probability`](#conformity_probability) | Gives the probability that the true value is inside the tolerance limits. |
| [`consensus_dersimonian_laird`](#consensus_dersimonian_laird) | Finds a consensus value of several results with the DerSimonian-Laird method. |
| [`consensus_mandel_paule`](#consensus_mandel_paule) | Finds a consensus value of several results with the Mandel-Paule method. |
| [`consistency_chi_square`](#consistency_chi_square) | Tests whether several results agree with each other. |
| [`consumer_risk`](#consumer_risk) | Gives the consumer risk of a measurement process. |
| [`degree_of_equivalence`](#degree_of_equivalence) | Gives the degree of equivalence of a result to a reference value. |
| [`degree_of_equivalence_to_weighted_mean`](#degree_of_equivalence_to_weighted_mean) | Gives the degree of equivalence of one result to the weighted mean of all results. |
| [`en_number`](#en_number) | Gives the En number from expanded uncertainties. |
| [`guard_band_simple`](#guard_band_simple) | Gives a guard band width as a multiple of the expanded uncertainty. |
| [`measurement_capability_index`](#measurement_capability_index) | Gives the measurement capability index of a tolerance. |
| [`nonconformance_probability`](#nonconformance_probability) | Gives the probability that the true value is outside the tolerance limits. |
| [`pairwise_degree_of_equivalence`](#pairwise_degree_of_equivalence) | Gives the degree of equivalence of two independent results. |
| [`producer_risk`](#producer_risk) | Gives the producer risk of a measurement process. |
| [`score_class`](#score_class) | Puts a score in a class. |
| [`test_uncertainty_ratio`](#test_uncertainty_ratio) | Gives the test uncertainty ratio of a tolerance. |
| [`z_prime_score`](#z_prime_score) | Gives the z prime score of a result. |
| [`z_score`](#z_score) | Gives the z score of a result. |
| [`zeta_score`](#zeta_score) | Gives the zeta score of a result. |
| [`coverage_probability_trapezoidal`](#coverage_probability_trapezoidal) | Tells you how likely a value of a symmetric trapezoid distribution is to fall within a given number of standard deviations of the centre. |
| [`coverage_factor_arcsine`](#coverage_factor_arcsine) | Gives the coverage factor for an input that follows an arcsine (U-shaped) distribution, for example a value that swings between two limits. |
| [`coverage_region_probability`](#coverage_region_probability) | Tells you how likely the true values of several outputs are to be inside a round region around the estimate, when the outputs follow a normal distribution. |
| [`coverage_region_factor`](#coverage_region_factor) | Gives the radius of the round region that holds a chosen share of the likely values of several outputs. |
| [`uncertainty_budget`](#uncertainty_budget) | Does the whole job in one call. |
| [`uncertainty_contributions`](#uncertainty_contributions) | Tells you how much each input adds to the combined uncertainty, in the unit of the result. |
| [`contribution_shares`](#contribution_shares) | Tells you what share of the total variance each input causes, so you can see which input to improve first. |
| [`relative_uncertainty_power_model`](#relative_uncertainty_power_model) | Gives the relative uncertainty of a result that is a product of inputs, each raised to a power. |
| [`uniform_open`](#uniform_open) | Turns random bits into a random number between 0 and 1. |
| [`sample`](#sample) | Draws one random value from a distribution that you describe. |
| [`mc_summary`](#mc_summary) | Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. |
| [`gum_validation`](#gum_validation) | Checks the answer of the GUM method against the answer of a Monte Carlo run. |
| [`mc_multivariate_summary`](#mc_multivariate_summary) | Finds the mean and the covariance of several outputs from the trials of a Monte Carlo run. |
| [`mc_coverage_region_factor`](#mc_coverage_region_factor) | Finds the radius of the region that holds a chosen share of the Monte Carlo trials of several outputs. |

Not in this language: monte_carlo_fixed, monte_carlo_fixed_correlated, monte_carlo_adaptive

The three Monte Carlo drivers above are not in the Perl module. Make the model values yourself and use `mc_summary` on them.

### `combined_standard_uncertainty`

**In plain words:** Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. Use it when the inputs are not linked to each other.

- **Call:** `my $result = combined_standard_uncertainty(\@c, \@u);` Import it with `use Math::RiceMath::Gum qw(combined_standard_uncertainty);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | array reference of numbers | in the unit of the result per unit of each input | the sensitivity coefficients, in the unit of the result per unit of each input | Each must be finite. The list must have at least one value. |
| `u` | array reference of numbers | in the unit of each input | the standard uncertainties of the inputs, in the unit of each input | Each must be finite and not negative. The list must be as long as `c`. |

- **Result:** The combined standard uncertainty, in the unit of the result.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is not finite (NaN or infinity), a standard uncertainty is negative, a list is empty, or the lists have different lengths. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(combined_standard_uncertainty);

printf "%.6g\n", combined_standard_uncertainty( [3, 2], [0.1, 0.2] );
```

```text
0.5
```

- **Method:** It adds the squares of each coefficient times its uncertainty and takes the square root.

### `combined_standard_uncertainty_correlated`

**In plain words:** Tells you how uncertain a result is when some inputs are linked to each other. You give the strength of each link as a correlation number.

- **Call:** `my $result = combined_standard_uncertainty_correlated(\@c, \@u, \@r);` Import it with `use Math::RiceMath::Gum qw(combined_standard_uncertainty_correlated);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | array reference of numbers | in the unit of the result per unit of each input | the sensitivity coefficients, in the unit of the result per unit of each input | Each must be finite. |
| `u` | array reference of numbers | in the unit of each input | the standard uncertainties, in the unit of each input | Each must be finite and not negative. |
| `r` | array reference of numbers | with no unit | the correlation matrix, with no unit, as a flat list row by row | It must hold n times n values. Each value is from -1 to 1, the matrix is symmetric, and the diagonal is 1. |

- **Result:** The combined standard uncertainty, in the unit of the result.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is not 1, a value is outside -1 to 1, or the matrix gives a negative variance. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(combined_standard_uncertainty_correlated);

printf "%.6g\n", combined_standard_uncertainty_correlated( [1, 1], [0.1, 0.1], [1, 0.5, 0.5, 1] );
```

```text
0.173205
```

- **Method:** It adds the products of two coefficients, two uncertainties and their correlation for every pair of inputs, then takes the square root.

### `combined_standard_uncertainty_covariance`

**In plain words:** Tells you how uncertain a result is when you know the covariance table of the inputs. Use it when you have covariances and not correlations.

- **Call:** `my $result = combined_standard_uncertainty_covariance(\@c, \@v);` Import it with `use Math::RiceMath::Gum qw(combined_standard_uncertainty_covariance);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | array reference of numbers | in the unit of the result per unit of each input | the sensitivity coefficients, in the unit of the result per unit of each input | Each must be finite. |
| `v` | array reference of numbers | in the product of the units of the two inputs | the covariance matrix as a flat list row by row, in the product of the units of the two inputs | It must hold n times n values. It is symmetric, and the diagonal values are not negative. |

- **Result:** The combined standard uncertainty, in the unit of the result.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is negative, or the matrix gives a negative variance. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(combined_standard_uncertainty_covariance);

printf "%.6g\n", combined_standard_uncertainty_covariance( [1, 1], [0.01, 0.005, 0.005, 0.01] );
```

```text
0.173205
```

- **Method:** It adds the products of two coefficients and their covariance for every pair of inputs, then takes the square root.

### `output_covariance`

**In plain words:** Tells you how several results vary together, when you know how each result changes with each input and how the inputs vary together.

- **Call:** `output_covariance(\@c, $m, \@v, \@out);` Import it with `use Math::RiceMath::Gum qw(output_covariance);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | array reference of numbers | in the unit of the result per unit of each input | the sensitivity matrix: `m` rows, one row for each result, in the unit of the result per unit of each input | Each value must be finite. |
| `m` | integer | with no unit | the number of results, with no unit | It must be 1 or more. |
| `v` | array reference of numbers | in the product of the input units | the covariance matrix of the inputs, in the product of the input units | It must be square and symmetric. |
| `out` | array reference of numbers | none | the buffer for the answer | It must hold `m*m` values. |

- **Result:** No value. It writes the output covariance matrix into `out`, row by row, in the product of the result units.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: a value is not finite, `m` is 0, or a buffer has the wrong length. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(output_covariance);

my @out = (0) x 4;
output_covariance( [1, 2, 3, 4], 2, [0.01, 0, 0, 0.04], \@out );
print join( ' ', map { sprintf '%.6g', $_ } @out ), "\n";
```

```text
0.17 0.35 0.35 0.73
```

- **Method:** It computes the matrix product c times v times the transpose of c.

### `output_correlation`

**In plain words:** Turns a covariance matrix of results into a correlation matrix, so you can see how strongly the results are linked.

- **Call:** `output_correlation(\@u_y, $m, \@out);` Import it with `use Math::RiceMath::Gum qw(output_correlation);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u_y` | array reference of numbers | in the product of the result units | the covariance matrix of the results, in the product of the result units | It must be square, with `m*m` values and no negative diagonal value. |
| `m` | integer | with no unit | the number of results, with no unit | It must be 1 or more. |
| `out` | array reference of numbers | none | the buffer for the answer | It must hold `m*m` values. |

- **Result:** No value. It writes the correlation matrix into `out`, with no unit. Each value is between -1 and 1.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: a value is not finite, `m` is 0, a diagonal value is negative or zero, or a buffer has the wrong length. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(output_correlation);

my @out = (0) x 4;
output_correlation( [0.04, 0.02, 0.02, 0.09], 2, \@out );
print join( ' ', map { sprintf '%.6g', $_ } @out ), "\n";
```

```text
1 0.333333 0.333333 1
```

- **Method:** It divides each covariance by the square root of the two variances that belong to it.

### `sensitivity_coefficients`

**In plain words:** Tells you how much the result changes when you change one input a little. It does this for every input, and it also gives you the result itself. You write the model one time and the library does the rest.

- **Call:** `my $result = sensitivity_coefficients($model, \@x, \@work, \@c);` Import it with `use Math::RiceMath::Gum qw(sensitivity_coefficients);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` object | none | your model, written with the `Model` trait | none |
| `x` | array reference of numbers | in their own units | the input values, in their own units | Each must be finite. The list must have at least one value. |
| `work` | array reference of numbers | none | a work list of dual numbers, as long as `x` | none |
| `c` | array reference of numbers | none | an output list, as long as `x` | The function writes the coefficients here. |

- **Result:** The value of the model at `x`, in the unit of the result. The function also fills `c`.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is not finite, `x` is empty, a buffer has the wrong length, or the model gives a value that is not finite. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(sensitivity_coefficients);

my $model = Math::RiceMath::Gum::Model->new( eval => sub { $_[0][0] * $_[0][1] } );
my @c = (0, 0);
my $y = sensitivity_coefficients( $model, [ 2, 3 ], [ 0, 0 ], \@c );
printf "y = %.6g, c = %s\n", $y, join q{ }, map { sprintf q{%.6g}, $_ } @c;
```

```text
y = 6, c = 3 2
```

- **Method:** It runs the model once for each input with dual numbers, which gives exact derivatives and needs no step size.

### `mixed_derivatives`

**In plain words:** Tells you how the result changes when you change two inputs together. You need it when the first-order sensitivities are not enough.

- **Call:** `my $result = mixed_derivatives($model, \@x, $i, $j, \@work);` Import it with `use Math::RiceMath::Gum qw(mixed_derivatives);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` object | none | your model, written with the `Model` trait | none |
| `x` | array reference of numbers | in their own units | the input values, in their own units | Each must be finite. The list must have at least one value. |
| `i` | integer | none | the index of the first input, from 0 to the length of `x` minus 1 | none |
| `j` | integer | none | the index of the second input, from 0 to the length of `x` minus 1 | none |
| `work` | array reference of numbers | none | a work list of jets, as long as `x` | none |

- **Result:** The value of the model and its derivatives up to order three along the two chosen inputs.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is not finite, `x` is empty, `i` or `j` is not less than the length of `x`, the work list has the wrong length, or the model gives a value that is not finite. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(mixed_derivatives);

my $model = Math::RiceMath::Gum::Model->new( eval => sub { $_[0][0] * $_[0][1] } );
my $d = mixed_derivatives( $model, [ 2, 3 ], 0, 1, [ 0, 0 ] );
printf "value = %.6g, d_i = %.6g, d_j = %.6g, d_ij = %.6g\n", @{$d}{qw(value d_i d_j d_ij)};
```

```text
value = 6, d_i = 3, d_j = 2, d_ij = 1
```

- **Method:** It runs the model with jets, which carry the derivatives through each step of the calculation.

### `second_order_standard_uncertainty`

**In plain words:** Tells you how uncertain a result is when the model bends a lot. The simple method can be too small then. Use this one when the inputs are independent and follow the normal distribution.

- **Call:** `my $result = second_order_standard_uncertainty($model, \@x, \@u, \@work);` Import it with `use Math::RiceMath::Gum qw(second_order_standard_uncertainty);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` object | none | your model, written with the `Model` trait | none |
| `x` | array reference of numbers | in their own units | the input values, in their own units | Each must be finite. The list must have at least one value. |
| `u` | array reference of numbers | in the unit of each input | the standard uncertainties, in the unit of each input | Each must be finite and not negative. The list must be as long as `x`. |
| `work` | array reference of numbers | none | a work list of jets, as long as `x` | none |

- **Result:** The combined standard uncertainty with second-order terms, in the unit of the result.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is not finite, a list is empty or has the wrong length, a standard uncertainty is negative, or the result is not a real number. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(second_order_standard_uncertainty);

my $model = Math::RiceMath::Gum::Model->new( eval => sub { $_[0][0] * $_[0][1] } );
printf "%.6g\n", second_order_standard_uncertainty( $model, [2, 3], [0.1, 0.2], [ 0, 0 ] );
```

```text
0.5004
```

- **Method:** It adds the second derivatives of the model to the first-order sum, using jets.

### `effective_degrees_of_freedom`

**In plain words:** Tells you how much data supports the final uncertainty. You need it to choose the right coverage factor when some inputs come from few measurements.

- **Call:** `my $result = effective_degrees_of_freedom(\@c, \@u, \@nu);` Import it with `use Math::RiceMath::Gum qw(effective_degrees_of_freedom);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | array reference of numbers | in the unit of the result per unit of each input | the sensitivity coefficients, in the unit of the result per unit of each input | Each must be finite. |
| `u` | array reference of numbers | in the unit of each input | the standard uncertainties, in the unit of each input | Each must be finite and not negative. |
| `nu` | array reference of numbers | with no unit | the degrees of freedom of each input, with no unit | Each must be greater than 0. Infinity is allowed. |

- **Result:** The effective degrees of freedom, with no unit. It can be infinity.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is not finite (except infinity in `nu`), a standard uncertainty is negative, a degrees-of-freedom value is zero or negative, a list is empty or has the wrong length, or all contributions are zero. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(effective_degrees_of_freedom);

printf "%.6g\n", effective_degrees_of_freedom( [1, 1, 1], [0.5, 0.3, 0.2], [5, 10, 20] );
```

```text
10.7842
```

- **Method:** It uses the Welch-Satterthwaite formula, which divides the fourth power of the combined uncertainty by the sum of each contribution to the fourth power over its degrees of freedom.

### `type_b_degrees_of_freedom`

**In plain words:** Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. You say how sure you are of that uncertainty.

- **Call:** `my $result = type_b_degrees_of_freedom($relative_uncertainty);` Import it with `use Math::RiceMath::Gum qw(type_b_degrees_of_freedom);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `relative_uncertainty` | number | with no unit | how uncertain the uncertainty itself is, as a fraction with no unit | It must be finite and not negative. A value of 0.25 means 25 percent. |

- **Result:** The degrees of freedom, with no unit. A value of 0 gives infinity.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: the input is not finite or is negative, or the result is too large to store. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(type_b_degrees_of_freedom);

printf "%.6g\n", type_b_degrees_of_freedom( 0.25 );
```

```text
8
```

- **Method:** It divides 1 by two times the square of the relative uncertainty.

### `type_a_evaluation`

**In plain words:** Finds the best value and its uncertainty from repeated measurements of the same thing.

- **Call:** `my $result = type_a_evaluation(\@values);` Import it with `use Math::RiceMath::Gum qw(type_a_evaluation);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | array reference of numbers | in their own unit | the repeated observations, in their own unit | Each must be finite. You need at least 2. |

- **Result:** A record with the mean, the sample standard deviation, the standard uncertainty of the mean (the deviation divided by the square root of n) and the degrees of freedom (n - 1, with no unit).
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: you give fewer than 2 values, a value is not finite, or an intermediate result is not finite. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(type_a_evaluation);

my $t = type_a_evaluation( [9, 10, 11] );
printf "mean = %.6g, sd = %.6g, u = %.6g, nu = %.6g\n", @{$t}{qw(mean standard_deviation standard_uncertainty degrees_of_freedom)};
```

```text
mean = 10, sd = 1, u = 0.57735, nu = 2
```

- **Method:** It computes the mean and the sample standard deviation with n - 1 in the divisor.

### `type_a_covariance_of_means`

**In plain words:** Tells you how the means of two series of paired observations vary together.

- **Call:** `my $result = type_a_covariance_of_means(\@x, \@y);` Import it with `use Math::RiceMath::Gum qw(type_a_covariance_of_means);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference of numbers | in their own unit | the first series of observations, in their own unit | Each must be finite. You need at least 2. |
| `y` | array reference of numbers | in its own unit | the second series, in its own unit | It must have as many values as `x`. |

- **Result:** The covariance of the two means, in the product of the two units.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: you give fewer than 2 pairs, the lists have different lengths, or a value is not finite. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(type_a_covariance_of_means);

printf "%.6g\n", type_a_covariance_of_means( [1, 2, 3, 4], [2, 4, 5, 9] );
```

```text
0.916667
```

- **Method:** It sums the products of the deviations from each mean and divides by n times n - 1.

### `type_a_correlation`

**In plain words:** Tells you how strongly two series of paired observations are linked, as a number from -1 to 1.

- **Call:** `my $result = type_a_correlation(\@x, \@y);` Import it with `use Math::RiceMath::Gum qw(type_a_correlation);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference of numbers | in their own unit | the first series of observations, in their own unit | Each must be finite. You need at least 2. |
| `y` | array reference of numbers | in its own unit | the second series, in its own unit | It must have as many values as `x`. |

- **Result:** The correlation, with no unit, from -1 to 1.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: you give fewer than 2 pairs, the lists have different lengths, a value is not finite, or one series has no spread. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(type_a_correlation);

printf "%.6g\n", type_a_correlation( [1, 2, 3, 4], [2, 4, 5, 9] );
```

```text
0.964764
```

- **Method:** It divides the covariance of the means by the product of the two standard uncertainties of the means.

### `type_b_rectangular`

**In plain words:** Turns the limits of a value into a standard uncertainty when every value between the limits is equally likely.

- **Call:** `my $result = type_b_rectangular($half_width);` Import it with `use Math::RiceMath::Gum qw(type_b_rectangular);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | number | in the unit of the quantity | the distance from the centre to a limit, in the unit of the quantity | It must be finite and not negative. |

- **Result:** The standard uncertainty, in the unit of the half-width.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: the half-width is not finite or is negative. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(type_b_rectangular);

printf "%.6g\n", type_b_rectangular( 0.3 );
```

```text
0.173205
```

- **Method:** It divides the half-width by the square root of 3.

### `type_b_triangular`

**In plain words:** Turns the limits of a value into a standard uncertainty when values near the centre are more likely than values near the limits.

- **Call:** `my $result = type_b_triangular($half_width);` Import it with `use Math::RiceMath::Gum qw(type_b_triangular);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | number | in the unit of the quantity | the distance from the centre to a limit, in the unit of the quantity | It must be finite and not negative. |

- **Result:** The standard uncertainty, in the unit of the half-width.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: the half-width is not finite or is negative. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(type_b_triangular);

printf "%.6g\n", type_b_triangular( 0.3 );
```

```text
0.122474
```

- **Method:** It divides the half-width by the square root of 6.

### `type_b_arcsine`

**In plain words:** Turns the limits of a value into a standard uncertainty when the value swings between the limits and is most often near them.

- **Call:** `my $result = type_b_arcsine($half_width);` Import it with `use Math::RiceMath::Gum qw(type_b_arcsine);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | number | in the unit of the quantity | the distance from the centre to a limit, in the unit of the quantity | It must be finite and not negative. |

- **Result:** The standard uncertainty, in the unit of the half-width.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: the half-width is not finite or is negative. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(type_b_arcsine);

printf "%.6g\n", type_b_arcsine( 0.3 );
```

```text
0.212132
```

- **Method:** It divides the half-width by the square root of 2.

### `type_b_trapezoidal`

**In plain words:** Turns the limits of a value into a standard uncertainty when the distribution is a trapezoid: flat in the middle and sloped at the ends.

- **Call:** `my $result = type_b_trapezoidal($half_width, $beta);` Import it with `use Math::RiceMath::Gum qw(type_b_trapezoidal);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | number | in the unit of the quantity | the distance from the centre to a limit, in the unit of the quantity | It must be finite and not negative. |
| `beta` | number | with no unit | the ratio of the flat half-width to the full half-width, with no unit | It must be from 0 to 1. |

- **Result:** The standard uncertainty, in the unit of the half-width.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: the half-width or `beta` is not finite, the half-width is negative, or `beta` is outside 0 to 1. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(type_b_trapezoidal);

printf "%.6g\n", type_b_trapezoidal( 0.3, 0.5 );
```

```text
0.136931
```

- **Method:** It multiplies the half-width by the square root of (1 + beta squared) over 6.

### `type_b_curvilinear_trapezoidal`

**In plain words:** Turns the limits of a value into a standard uncertainty when the limits themselves are not exact, as for a volume that depends on temperature.

- **Call:** `my $result = type_b_curvilinear_trapezoidal($half_width, $d);` Import it with `use Math::RiceMath::Gum qw(type_b_curvilinear_trapezoidal);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | number | in the unit of the quantity | the half-width of the outer limits, in the unit of the quantity | It must be finite and not negative. |
| `d` | number | in the same unit | how much the limits can move, in the same unit | It must be from 0 to the half-width. |

- **Result:** The standard uncertainty, in the unit of the half-width.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: a value is not finite, the half-width is negative, or `d` is outside 0 to the half-width. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(type_b_curvilinear_trapezoidal);

printf "%.6g\n", type_b_curvilinear_trapezoidal( 0.3, 0.1 );
```

```text
0.176383
```

- **Method:** It takes the square root of a squared over 3 plus d squared over 9, where a is the half-width.

### `normal_cdf`

**In plain words:** Tells you how likely it is that a normal value is at or below a given number. The number is counted in standard deviations from the mean.

- **Call:** `my $result = normal_cdf($z);` Import it with `use Math::RiceMath::Gum qw(normal_cdf);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | number | with no unit | the value, in standard deviations, with no unit | It can be any number, and it can be infinity. It cannot be NaN. |

- **Result:** The cumulative probability, from 0 to 1.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: `z` is NaN. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(normal_cdf);

printf "%.6g\n", normal_cdf( 1.96 );
```

```text
0.975002
```

- **Method:** It evaluates the normal distribution function with the error function.

### `normal_quantile`

**In plain words:** Tells you which value has a given share of the normal values below it. It is the opposite of `normal_cdf`.

- **Call:** `my $result = normal_quantile($p);` Import it with `use Math::RiceMath::Gum qw(normal_quantile);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | with no unit | the cumulative probability, with no unit | It must be finite and strictly between 0 and 1. |

- **Result:** The value, in standard deviations, with no unit.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: `p` is not finite, or is 0 or 1 or outside that range. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- `Math::RiceMath::Gum::Error::NoConvergence` (field `reason`): an iterative search did not end within its limit. Check that the inputs are in the usual range, then call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(normal_quantile);

printf "%.6g\n", normal_quantile( 0.975 );
```

```text
1.95996
```

- **Method:** It inverts the normal distribution function with a rational approximation and a refinement step.

### `student_t_cdf`

**In plain words:** Tells you how likely it is that a Student t value is at or below a given number. Use it when you have little data.

- **Call:** `my $result = student_t_cdf($t, $nu);` Import it with `use Math::RiceMath::Gum qw(student_t_cdf);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | number | with no unit | the value, with no unit | It must not be NaN. |
| `nu` | number | with no unit | the degrees of freedom, with no unit | It must be finite and greater than 0. It can be a fraction. |

- **Result:** The cumulative probability, from 0 to 1.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: `t` is NaN, `nu` is not finite, `nu` is zero or negative, or the calculation does not converge. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(student_t_cdf);

printf "%.6g\n", student_t_cdf( 2.0, 10 );
```

```text
0.963306
```

- **Method:** It uses the regularized incomplete beta function.

### `student_t_quantile`

**In plain words:** Tells you which Student t value has a given share of the values below it. It is the opposite of `student_t_cdf`.

- **Call:** `my $result = student_t_quantile($p, $nu);` Import it with `use Math::RiceMath::Gum qw(student_t_quantile);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | with no unit | the cumulative probability, with no unit | It must be finite and strictly between 0 and 1. |
| `nu` | number | with no unit | the degrees of freedom, with no unit | It must be finite and greater than 0. |

- **Result:** The t value, with no unit.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: `p` is outside 0 to 1, `nu` is not finite or is not positive, or the calculation does not converge. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- `Math::RiceMath::Gum::Error::NoConvergence` (field `reason`): an iterative search did not end within its limit. Check that the inputs are in the usual range, then call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(student_t_quantile);

printf "%.6g\n", student_t_quantile( 0.975, 10 );
```

```text
2.22814
```

- **Method:** It searches for the value whose cumulative probability equals `p`.

### `coverage_factor`

**In plain words:** Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. Use 0.95 for the usual range of 95 in 100.

- **Call:** `my $result = coverage_factor($p, $nu);` Import it with `use Math::RiceMath::Gum qw(coverage_factor);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | with no unit | the coverage probability, with no unit | It must be finite and strictly between 0 and 1. |
| `nu` | number | with no unit | the degrees of freedom, with no unit | It must be greater than 0. Infinity selects the normal distribution. |

- **Result:** The coverage factor k, with no unit.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: `p` is outside 0 to 1 or is not finite, `nu` is NaN or is not positive, or the calculation does not converge. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- `Math::RiceMath::Gum::Error::NoConvergence` (field `reason`): an iterative search did not end within its limit. Check that the inputs are in the usual range, then call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(coverage_factor);

printf "%.6g\n", coverage_factor( 0.95, 10 );
```

```text
2.22814
```

- **Method:** It takes the quantile of the Student t distribution, or of the normal distribution for infinite `nu`, for a symmetric range.

### `expanded_uncertainty`

**In plain words:** Tells you the wide range around your result that holds the true value with the chance you want. It is the number that you report with a result.

- **Call:** `my $result = expanded_uncertainty($u_c, $p, $nu);` Import it with `use Math::RiceMath::Gum qw(expanded_uncertainty);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u_c` | number | in the unit of the result | the combined standard uncertainty, in the unit of the result | It must be finite and not negative. |
| `p` | number | with no unit | the coverage probability, with no unit | It must be finite and strictly between 0 and 1. |
| `nu` | number | with no unit | the degrees of freedom, with no unit | It must be greater than 0. Infinity is allowed. |

- **Result:** The expanded uncertainty, in the unit of the result.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: `u_c` is negative or not finite, `p` is outside 0 to 1, or `nu` is NaN or not positive. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- `Math::RiceMath::Gum::Error::NoConvergence` (field `reason`): an iterative search did not end within its limit. Check that the inputs are in the usual range, then call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(expanded_uncertainty);

printf "%.6g\n", expanded_uncertainty( 0.5, 0.95, 10 );
```

```text
1.11407
```

- **Method:** It multiplies `u_c` by the coverage factor.

### `coverage_probability`

**In plain words:** Tells you how likely it is that the true value is inside a range of a given width. It is the opposite of `coverage_factor`.

- **Call:** `my $result = coverage_probability($k, $nu);` Import it with `use Math::RiceMath::Gum qw(coverage_probability);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number | with no unit | the coverage factor, with no unit | It must not be negative. Infinity is allowed. |
| `nu` | number | with no unit | the degrees of freedom, with no unit | It must be greater than 0. Infinity is allowed. |

- **Result:** The coverage probability, from 0 to 1. A `k` of infinity gives 1.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: `k` is negative or NaN, or `nu` is NaN or not positive. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(coverage_probability);

printf "%.6g\n", coverage_probability( 2.0, 10 );
```

```text
0.926612
```

- **Method:** It takes the probability that a Student t value, or a normal value, lies between minus `k` and `k`.

### `coverage_factor_trapezoidal`

**In plain words:** Gives the coverage factor for an input that follows a symmetric trapezoid distribution. Use it when the limits of the input are known but its shape is not a bell.

- **Call:** `my $result = coverage_factor_trapezoidal($p, $beta);` Import it with `use Math::RiceMath::Gum qw(coverage_factor_trapezoidal);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | with no unit | the coverage probability, with no unit | It must be greater than 0 and less than 1. |
| `beta` | number | with no unit | the ratio of the flat top to the full base, with no unit | It must be from 0 to 1. |

- **Result:** The coverage factor, with no unit.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: `p` or `beta` is not finite or is outside its limits. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- `Math::RiceMath::Gum::Error::NoConvergence` (field `reason`): an iterative search did not end within its limit. Check that the inputs are in the usual range, then call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(coverage_factor_trapezoidal);

printf "%.6g\n", coverage_factor_trapezoidal( 0.95, 0.5 );
```

```text
1.76663
```

- **Method:** It finds the half-width that holds the probability `p` and divides it by the standard deviation of the trapezoid.

### `coverage_probability_trapezoidal`

**In plain words:** Tells you how likely a value of a symmetric trapezoid distribution is to fall within a given number of standard deviations of the centre.

- **Call:** `my $result = coverage_probability_trapezoidal($k, $beta);` Import it with `use Math::RiceMath::Gum qw(coverage_probability_trapezoidal);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number | with no unit | the coverage factor, with no unit | It must be finite and not negative. |
| `beta` | number | with no unit | the ratio of the flat top to the full base, with no unit | It must be from 0 to 1. |

- **Result:** The coverage probability, with no unit, from 0 to 1.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: `k` or `beta` is not finite or is outside its limits. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(coverage_probability_trapezoidal);

printf "%.6g\n", coverage_probability_trapezoidal( 2.0, 0.5 );
```

```text
0.989878
```

- **Method:** It integrates the trapezoid density from -k to k standard deviations.

### `coverage_factor_arcsine`

**In plain words:** Gives the coverage factor for an input that follows an arcsine (U-shaped) distribution, for example a value that swings between two limits.

- **Call:** `my $result = coverage_factor_arcsine($p);` Import it with `use Math::RiceMath::Gum qw(coverage_factor_arcsine);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | with no unit | the coverage probability, with no unit | It must be greater than 0 and less than 1. |

- **Result:** The coverage factor, with no unit.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: `p` is not finite or is outside its limits. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- `Math::RiceMath::Gum::Error::NoConvergence` (field `reason`): an iterative search did not end within its limit. Check that the inputs are in the usual range, then call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(coverage_factor_arcsine);

printf "%.6g\n", coverage_factor_arcsine( 0.95 );
```

```text
1.40985
```

- **Method:** It computes the square root of 2 times the sine of pi times p over 2.

### `coverage_region_probability`

**In plain words:** Tells you how likely the true values of several outputs are to be inside a round region around the estimate, when the outputs follow a normal distribution.

- **Call:** `my $result = coverage_region_probability($k, $m);` Import it with `use Math::RiceMath::Gum qw(coverage_region_probability);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number | with no unit | the radius of the region, in standard deviations, with no unit | It must be finite and not negative. |
| `m` | integer | with no unit | the number of outputs, with no unit | It must be 1 or more. |

- **Result:** The probability, with no unit, from 0 to 1.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: `k` is not finite or is negative, or `m` is 0. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(coverage_region_probability);

printf "%.6g\n", coverage_region_probability( 2.0, 3 );
```

```text
0.738536
```

- **Method:** It evaluates the chi-squared distribution function with `m` degrees of freedom at k squared.

### `coverage_region_factor`

**In plain words:** Gives the radius of the round region that holds a chosen share of the likely values of several outputs.

- **Call:** `my $result = coverage_region_factor($p, $m);` Import it with `use Math::RiceMath::Gum qw(coverage_region_factor);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | with no unit | the coverage probability, with no unit | It must be greater than 0 and less than 1. |
| `m` | integer | with no unit | the number of outputs, with no unit | It must be 1 or more. |

- **Result:** The radius `k`, in standard deviations, with no unit.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: `p` is not finite or is outside its limits, `m` is 0, or the search does not converge. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- `Math::RiceMath::Gum::Error::NoConvergence` (field `reason`): an iterative search did not end within its limit. Check that the inputs are in the usual range, then call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(coverage_region_factor);

printf "%.6g\n", coverage_region_factor( 0.95, 3 );
```

```text
2.79548
```

- **Method:** It solves the chi-squared distribution function with `m` degrees of freedom for k squared.

### `uncertainty_budget`

**In plain words:** Does the whole job in one call. It finds the result, its uncertainty and the range to report. Use it when you want one answer and not each step.

- **Call:** `my $result = uncertainty_budget($model, \@x, \@u, \@nu, \@r, $p, \@work, \@c);` Import it with `use Math::RiceMath::Gum qw(uncertainty_budget);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model` object | none | your model, written with the `Model` trait | none |
| `x` | array reference of numbers | in their own units | the input values, in their own units | Each must be finite. The list must have at least one value. |
| `u` | array reference of numbers | in the unit of each input | the standard uncertainties, in the unit of each input | Each must be finite and not negative. |
| `nu` | array reference of numbers | with no unit | the degrees of freedom of each input, with no unit | Each must be greater than 0. Infinity is allowed. |
| `r` | array reference of numbers | none | the correlation matrix, or none | If you give it, every `nu` must be infinity. |
| `p` | number | with no unit | the coverage probability, with no unit | It must be finite and strictly between 0 and 1. |
| `work` | array reference of numbers | none | a work list of dual numbers, as long as `x` | none |
| `c` | array reference of numbers | none | an output list, as long as `x`, for the sensitivity coefficients | none |

- **Result:** A budget with the result `y`, the combined standard uncertainty, the effective degrees of freedom, the coverage factor and the expanded uncertainty.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: any step below it fails, or when you give a correlation matrix and a finite degrees-of-freedom value. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- `Math::RiceMath::Gum::Error::NoConvergence` (field `reason`): an iterative search did not end within its limit. Check that the inputs are in the usual range, then call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(uncertainty_budget);

my $model = Math::RiceMath::Gum::Model->new( eval => sub { $_[0][0] * $_[0][1] } );
my @c = (0, 0);
my $b = uncertainty_budget( $model, [2, 3], [0.1, 0.2], [10, 10], undef, 0.95, [ 0, 0 ], \@c );
printf "y = %.6g, uc = %.6g, nu_eff = %.6g, k = %.6g, U = %.6g\n", @{$b}{qw(y combined_standard_uncertainty effective_degrees_of_freedom coverage_factor expanded_uncertainty)};
```

```text
y = 6, uc = 0.5, nu_eff = 18.546, k = 2.0965, U = 1.04825
```

- **Method:** It runs the sensitivity, combination, degrees-of-freedom and coverage steps in this order.

### `uncertainty_contributions`

**In plain words:** Tells you how much each input adds to the combined uncertainty, in the unit of the result.

- **Call:** `my $result = uncertainty_contributions(\@c, \@u, \@out);` Import it with `use Math::RiceMath::Gum qw(uncertainty_contributions);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | array reference of numbers | in the unit of the result per unit of each input | the sensitivity coefficients, in the unit of the result per unit of each input | Each must be finite. |
| `u` | array reference of numbers | in the unit of each input | the standard uncertainties of the inputs, in the unit of each input | Each must be finite and not negative. |
| `out` | array reference of numbers | none | the buffer for the answer | It must be as long as `c`. |

- **Result:** The combined standard uncertainty, in the unit of the result. It also writes the absolute contribution of each input into `out`.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: a value is not finite, an uncertainty is negative, a list is empty, or the lists have different lengths. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(uncertainty_contributions);

my @out = (0, 0);
my $uc = uncertainty_contributions( [3, 2], [0.1, 0.2], \@out );
printf "uc = %.6g, out = %s\n", $uc, join q{ }, map { sprintf q{%.6g}, $_ } @out;
```

```text
uc = 0.5, out = 0.3 0.4
```

- **Method:** It writes the absolute value of each coefficient times its uncertainty, and returns the root of the sum of their squares.

### `contribution_shares`

**In plain words:** Tells you what share of the total variance each input causes, so you can see which input to improve first.

- **Call:** `my $result = contribution_shares(\@c, \@u, \@out);` Import it with `use Math::RiceMath::Gum qw(contribution_shares);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | array reference of numbers | in the unit of the result per unit of each input | the sensitivity coefficients, in the unit of the result per unit of each input | Each must be finite. |
| `u` | array reference of numbers | in the unit of each input | the standard uncertainties of the inputs, in the unit of each input | Each must be finite and not negative. |
| `out` | array reference of numbers | none | the buffer for the answer | It must be as long as `c`. |

- **Result:** The combined standard uncertainty, in the unit of the result. It also writes the share of each input into `out`, with no unit. The shares add up to 1.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: a value is not finite, an uncertainty is negative, a list is empty, the lists have different lengths, or the combined uncertainty is zero. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(contribution_shares);

my @out = (0, 0);
my $uc = contribution_shares( [3, 2], [0.1, 0.2], \@out );
printf "uc = %.6g, out = %s\n", $uc, join q{ }, map { sprintf q{%.6g}, $_ } @out;
```

```text
uc = 0.5, out = 0.36 0.64
```

- **Method:** It divides the square of each contribution by the sum of all squares.

### `relative_uncertainty_power_model`

**In plain words:** Gives the relative uncertainty of a result that is a product of inputs, each raised to a power. Use it for rules such as area = length times width.

- **Call:** `my $result = relative_uncertainty_power_model(\@p, \@x, \@u);` Import it with `use Math::RiceMath::Gum qw(relative_uncertainty_power_model);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | array reference of numbers | with no unit | the exponent of each input, with no unit | Each must be finite. |
| `x` | array reference of numbers | in their own units | the values of the inputs, in their own units | Each must be finite and not zero. |
| `u` | array reference of numbers | in the unit of each input | the standard uncertainties of the inputs, in the unit of each input | Each must be finite and not negative. |

- **Result:** The relative uncertainty of the result, with no unit.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: a value is not finite, an input value is zero, an uncertainty is negative, or the lists have different lengths. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(relative_uncertainty_power_model);

printf "%.6g\n", relative_uncertainty_power_model( [1, 1], [2, 3], [0.1, 0.2] );
```

```text
0.0833333
```

- **Method:** It takes the root of the sum of the squares of each exponent times the relative uncertainty of its input.

### `uniform_open`

**In plain words:** Turns random bits into a random number between 0 and 1. The number is never exactly 0 and never exactly 1.

- **Call:** `my $result = uniform_open($bits);` Import it with `use Math::RiceMath::Gum qw(uniform_open);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `bits` | integer or integer string | none | 64 random bits as an unsigned integer | Any value is allowed. |

- **Result:** A number strictly between 0 and 1, with no unit.
- **Errors:**
- This function throws no error.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(uniform_open);

printf "%.6g\n", uniform_open('9223372036854775808');
```

```text
0.5
```

- **Method:** It uses the top bits of the integer and adds one half, so that the value is exact.

### `sample`

**In plain words:** Draws one random value from a distribution that you describe. Use it to try one possible value of an input.

- **Call:** `my $result = sample($distribution, $rng);` Import it with `use Math::RiceMath::Gum qw(sample);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distribution` | `Distribution` object | none | one of normal (mean and standard deviation), rectangular (lower and upper), triangular (lower, mode and upper), arcsine (lower and upper) or Student t (mean, scale and degrees of freedom) | The numbers are in the unit of the quantity. |
| `rng` | `RandomSource` object | none | your random source | none |

- **Result:** One random value, in the unit of the quantity.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: a number is not finite, a standard deviation or scale is negative, `upper` is not greater than `lower`, the mode is outside the bounds, the degrees of freedom are not positive, or a gamma draw does not converge. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- `Math::RiceMath::Gum::Error::NoConvergence` (field `reason`): an iterative search did not end within its limit. Check that the inputs are in the usual range, then call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(sample);

my $rng = Math::RiceMath::Gum::RandomSource->new( next_u64 => sub { '9223372036854775808' } );
my $d = Math::RiceMath::Gum::Distribution->new( kind => 'rectangular', lower => 1, upper => 3 );
printf "%.6g\n", sample( $d, $rng );
```

```text
2
```

- **Method:** It uses the Box-Muller method for the normal distribution and the Marsaglia-Tsang method for the gamma draw of the Student t distribution.

### `mc_summary`

**In plain words:** Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. Use it when you ran the trials yourself.

- **Call:** `my $result = mc_summary(\@values, $p);` Import it with `use Math::RiceMath::Gum qw(mc_summary);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | array reference of numbers | in the unit of the result | the model values of all trials, in the unit of the result | Each must be finite. The function sorts the list in place. You need enough values for the chosen `p`. |
| `p` | number | with no unit | the coverage probability, with no unit | It must be finite and strictly between 0 and 1. |

- **Result:** The mean, the standard uncertainty, and the ends of the symmetric range and of the shortest range.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: a value is not finite, `p` is outside 0 to 1, or the list is too short for `p`. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(mc_summary);

my @values = ( 9.8, 10.1, 10.0, 9.9, 10.2, 10.05, 9.95, 10.15, 9.85, 10.0, 9.9, 10.1, 10.05, 9.95, 10.2, 9.8, 10.0, 10.1, 9.9, 10.05 );
my $s = mc_summary( \@values, 0.95 );
printf "mean = %.6g, u = %.6g, low = %.6g, high = %.6g\n", @{$s}{qw(mean standard_uncertainty symmetric_low symmetric_high)};
```

```text
mean = 10.0025, u = 0.120825, low = 9.8, high = 10.2
```

- **Method:** It sorts the values, finds the mean and standard deviation, and reads the range ends from the sorted list.

### `gum_validation`

**In plain words:** Checks the answer of the GUM method against the answer of a Monte Carlo run. It tells you if the two agree.

- **Call:** `my $result = gum_validation($y, $u_expanded, $low, $high, $u_mc, $significant_digits);` Import it with `use Math::RiceMath::Gum qw(gum_validation);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | number | in the unit of the result | the estimate of the GUM method, in the unit of the result | It must be finite. |
| `u_expanded` | number | in the unit of the result | the expanded uncertainty of the GUM method, in the unit of the result | It must be finite and not negative. |
| `low` | number | in the unit of the result | the low end of the Monte Carlo interval, in the unit of the result | It must be finite. |
| `high` | number | in the unit of the result | the high end of the Monte Carlo interval, in the unit of the result | It must be finite. |
| `u_mc` | number | in the unit of the result | the standard uncertainty of the Monte Carlo run, in the unit of the result | It must be finite and greater than 0. |
| `significant_digits` | integer | with no unit | how many digits of the uncertainty you report, with no unit | It must be from 1 to 6. |

- **Result:** A record with `d_low` and `d_high` (the differences of the interval ends), `delta` (the allowed difference) and `passed` (true when both differences are not greater than `delta`).
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: a value is not finite, an uncertainty is not positive, the digits are outside 1 to 6, or an intermediate result is not finite. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(gum_validation);

my $v = gum_validation( 10, 0.5, 9.5, 10.5, 0.25, 2 );
printf "d_low = %.6g, d_high = %.6g, delta = %.6g, passed = %d\n", @{$v}{qw(d_low d_high delta passed)};
```

```text
d_low = 0, d_high = 0, delta = 0.005, passed = 1
```

- **Method:** It compares the end-point differences with half of 10 to the power of the last reported digit, as the validation test of JCGM 101 does.

### `mc_multivariate_summary`

**In plain words:** Finds the mean and the covariance of several outputs from the trials of a Monte Carlo run.

- **Call:** `mc_multivariate_summary(\@values, $m, \@estimate, \@covariance);` Import it with `use Math::RiceMath::Gum qw(mc_multivariate_summary);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | array reference of numbers | none | the trials, row by row: each row holds the `m` outputs of one trial | Each must be finite. |
| `m` | integer | with no unit | the number of outputs, with no unit | It must be 1 or more. |
| `estimate` | array reference of numbers | none | the buffer for the means | It must hold `m` values. |
| `covariance` | array reference of numbers | none | the buffer for the covariance matrix | It must hold `m*m` values. |

- **Result:** No value. It writes the means into `estimate` and the sample covariance matrix into `covariance`, in the units of the outputs.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: a value is not finite, `m` is 0, there are fewer than 2 trials, the length of `values` is not a multiple of `m`, or a buffer has the wrong length. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(mc_multivariate_summary);

my @estimate   = (0, 0);
my @covariance = (0) x 4;
mc_multivariate_summary( [ 1, 2, 2, 4, 3, 5 ], 2, \@estimate, \@covariance );
printf "mean = %s, cov = %s\n", join( q{ }, map { sprintf q{%.6g}, $_ } @estimate ), join q{ }, map { sprintf q{%.6g}, $_ } @covariance;
```

```text
mean = 2 3.66667, cov = 1 1.5 1.5 2.33333
```

- **Method:** It adds the values with compensation and divides the sums of products by the number of trials minus 1.

### `mc_coverage_region_factor`

**In plain words:** Finds the radius of the region that holds a chosen share of the Monte Carlo trials of several outputs.

- **Call:** `my $result = mc_coverage_region_factor(\@values, $m, \@estimate, \@covariance, $p, \@work);` Import it with `use Math::RiceMath::Gum qw(mc_coverage_region_factor);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | array reference of numbers | none | the trials, row by row: each row holds the `m` outputs of one trial | Each must be finite. |
| `m` | integer | with no unit | the number of outputs, with no unit | It must be 1 or more. |
| `estimate` | array reference of numbers | none | the means of the outputs | It must hold `m` values. |
| `covariance` | array reference of numbers | none | the covariance matrix of the outputs | It must hold `m*m` values. |
| `p` | number | with no unit | the coverage probability, with no unit | It must be greater than 0 and less than 1. |
| `work` | array reference of numbers | none | the buffer for the work | Its length must be `m*m` plus the number of trials. |

- **Result:** The radius of the region, with no unit.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: a value is not finite, `m` is 0, `p` is outside its limits, a buffer has the wrong length, or the covariance matrix is not positive definite. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- `Math::RiceMath::Gum::Error::NoConvergence` (field `reason`): an iterative search did not end within its limit. Check that the inputs are in the usual range, then call again.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(mc_coverage_region_factor mc_multivariate_summary);

my @estimate   = (0, 0);
my @covariance = (0) x 4;
my @values     = ( 1, 2, 2, 4, 3, 5 );
mc_multivariate_summary( \@values, 2, \@estimate, \@covariance );
printf "%.6g\n", mc_coverage_region_factor( \@values, 2, \@estimate, \@covariance, 0.5, [ (0) x 7 ] );
```

```text
1.1547
```

- **Method:** It sorts the squared Mahalanobis distances of the trials and takes the one at rank floor(p times M + 1/2).

### `acceptance_limits`

**In plain words:** Gives the acceptance interval for a chosen minimum probability of conformity.

- **Call:** `my @result = acceptance_limits($lower, $upper, $u, $min_probability);` Import it with `use Math::RiceMath::Gum qw(acceptance_limits);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lower` | number | see Meaning | Lower tolerance limit, in the unit of the measurand; -Inf allowed. | As stated. |
| `upper` | number | see Meaning | Upper tolerance limit, above lower; +Inf allowed. | As stated. |
| `u` | number | see Meaning | Standard uncertainty, greater than 0. | As stated. |
| `min_probability` | number | see Meaning | Minimum probability of conformity, strictly between 0 and 1. | As stated. |

- **Result:** List of [lower; upper] of acceptance limits.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is outside its limits. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(acceptance_limits);

print join( ' ', map { /^[a-z]/ ? $_ : sprintf '%.10g', $_ } acceptance_limits(-2, 2, 0.5, 0.95) ), "\n";
```

```text
-1.177573186 1.177573186
```

- **Method:** It follows the Rust function of the same name.

### `acceptance_limits_guarded`

**In plain words:** Gives the acceptance interval that a guard band makes.

- **Call:** `my @result = acceptance_limits_guarded($lower, $upper, $w);` Import it with `use Math::RiceMath::Gum qw(acceptance_limits_guarded);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lower` | number | see Meaning | Lower tolerance limit. | As stated. |
| `upper` | number | see Meaning | Upper tolerance limit, above lower. | As stated. |
| `w` | number | see Meaning | Guard band width, finite; the band must leave an interval. | As stated. |

- **Result:** List of [lower; upper] of acceptance limits.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is outside its limits. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(acceptance_limits_guarded);

print join( ' ', map { /^[a-z]/ ? $_ : sprintf '%.10g', $_ } acceptance_limits_guarded(-2, 2, 0.5) ), "\n";
```

```text
-1.5 1.5
```

- **Method:** It follows the Rust function of the same name.

### `conformity_decision`

**In plain words:** Decides whether a measured value conforms, with a rule you choose.

- **Call:** `my @result = conformity_decision($y, $u, $lower, $upper, $rule, $parameter);` Import it with `use Math::RiceMath::Gum qw(conformity_decision);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | number | see Meaning | Measured value, finite. | As stated. |
| `u` | number | see Meaning | Standard uncertainty, greater than 0. | As stated. |
| `lower` | number | see Meaning | Lower tolerance limit. | As stated. |
| `upper` | number | see Meaning | Upper tolerance limit, above lower. | As stated. |
| `rule` | number | see Meaning | Integer: 0 simple acceptance, 1 guard band, 2 minimum probability. | As stated. |
| `parameter` | number | see Meaning | Guard band width for rule 1, minimum probability for rule 2; not used for rule 0. | As stated. |

- **Result:** List of the decision ('accept' or 'reject') and the probability of conformity.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is outside its limits. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(conformity_decision);

print join( ' ', map { /^[a-z]/ ? $_ : sprintf '%.10g', $_ } conformity_decision(0, 0.5, -2, 2, 0, 0) ), "\n";
```

```text
accept 0.9999366575
```

- **Method:** It follows the Rust function of the same name.

### `conformity_probability`

**In plain words:** Gives the probability that the true value is inside the tolerance limits.

- **Call:** `my $result = conformity_probability($y, $u, $nu, $lower, $upper);` Import it with `use Math::RiceMath::Gum qw(conformity_probability);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | number | see Meaning | Measured value, finite. | As stated. |
| `u` | number | see Meaning | Standard uncertainty, greater than 0. | As stated. |
| `nu` | number | see Meaning | Degrees of freedom, greater than 0; Inf gives the normal distribution. | As stated. |
| `lower` | number | see Meaning | Lower tolerance limit. | As stated. |
| `upper` | number | see Meaning | Upper tolerance limit, above lower. | As stated. |

- **Result:** Probability in [0, 1].
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is outside its limits. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(conformity_probability);

print join( ' ', map { /^[a-z]/ ? $_ : sprintf '%.10g', $_ } conformity_probability(0, 1, 9**9**9, -2, 2) ), "\n";
```

```text
0.9544997361
```

- **Method:** It follows the Rust function of the same name.

### `consensus_dersimonian_laird`

**In plain words:** Finds a consensus value of several results with the DerSimonian-Laird method.

- **Call:** `my @result = consensus_dersimonian_laird($values, $uncertainties);` Import it with `use Math::RiceMath::Gum qw(consensus_dersimonian_laird);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | list of numbers | see Meaning | Real vector of at least two finite values. | As stated. |
| `uncertainties` | list of numbers | see Meaning | Real vector of standard uncertainties, same length, each greater than 0. | As stated. |

- **Result:** List of [mean; uncertainty of the mean; tau squared].
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is outside its limits. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(consensus_dersimonian_laird);

print join( ' ', map { /^[a-z]/ ? $_ : sprintf '%.10g', $_ } consensus_dersimonian_laird([10, 12, 11], [0.5, 0.5, 0.5]) ), "\n";
```

```text
11 0.5773502692 0.75
```

- **Method:** It follows the Rust function of the same name.

### `consensus_mandel_paule`

**In plain words:** Finds a consensus value of several results with the Mandel-Paule method.

- **Call:** `my @result = consensus_mandel_paule($values, $uncertainties);` Import it with `use Math::RiceMath::Gum qw(consensus_mandel_paule);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | list of numbers | see Meaning | Real vector of at least two finite values. | As stated. |
| `uncertainties` | list of numbers | see Meaning | Real vector of standard uncertainties, same length, each greater than 0. | As stated. |

- **Result:** List of [mean; uncertainty of the mean; tau squared].
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is outside its limits. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(consensus_mandel_paule);

print join( ' ', map { /^[a-z]/ ? $_ : sprintf '%.10g', $_ } consensus_mandel_paule([10, 12, 11], [0.5, 0.5, 0.5]) ), "\n";
```

```text
11 0.5773502692 0.75
```

- **Method:** It follows the Rust function of the same name.

### `consistency_chi_square`

**In plain words:** Tests whether several results agree with each other.

- **Call:** `my @result = consistency_chi_square($values, $uncertainties);` Import it with `use Math::RiceMath::Gum qw(consistency_chi_square);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | list of numbers | see Meaning | Real vector of at least two finite values. | As stated. |
| `uncertainties` | list of numbers | see Meaning | Real vector of standard uncertainties, same length, each greater than 0. | As stated. |

- **Result:** List of [chi square; degrees of freedom; p value].
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is outside its limits. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(consistency_chi_square);

print join( ' ', map { /^[a-z]/ ? $_ : sprintf '%.10g', $_ } consistency_chi_square([10, 12, 11], [0.5, 0.5, 0.5]) ), "\n";
```

```text
8 2 0.01831563889
```

- **Method:** It follows the Rust function of the same name.

### `consumer_risk`

**In plain words:** Gives the consumer risk of a measurement process.

- **Call:** `my $result = consumer_risk($y0, $u0, $lower, $upper, $a_lower, $a_upper, $u_m);` Import it with `use Math::RiceMath::Gum qw(consumer_risk);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y0` | number | see Meaning | Prior estimate of the value, finite. | As stated. |
| `u0` | number | see Meaning | Prior standard uncertainty, greater than 0. | As stated. |
| `lower` | number | see Meaning | Lower tolerance limit. | As stated. |
| `upper` | number | see Meaning | Upper tolerance limit, above lower. | As stated. |
| `a_lower` | number | see Meaning | Lower acceptance limit; NaN means no limit. | As stated. |
| `a_upper` | number | see Meaning | Upper acceptance limit; NaN means no limit. | As stated. |
| `u_m` | number | see Meaning | Standard uncertainty of the measurement, greater than 0. | As stated. |

- **Result:** Risk in [0, 1].
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is outside its limits. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(consumer_risk);

print join( ' ', map { /^[a-z]/ ? $_ : sprintf '%.10g', $_ } consumer_risk(0, 1, -2, 2, -2, 2, 0.5) ), "\n";
```

```text
0.01238874931
```

- **Method:** It follows the Rust function of the same name.

### `degree_of_equivalence`

**In plain words:** Gives the degree of equivalence of a result to a reference value.

- **Call:** `my @result = degree_of_equivalence($x, $u_x, $x_ref, $u_ref, $covariance);` Import it with `use Math::RiceMath::Gum qw(degree_of_equivalence);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | see Meaning | Result, finite. | As stated. |
| `u_x` | number | see Meaning | Standard uncertainty of the result, at least 0. | As stated. |
| `x_ref` | number | see Meaning | Reference value, finite. | As stated. |
| `u_ref` | number | see Meaning | Standard uncertainty of the reference, at least 0. | As stated. |
| `covariance` | number | see Meaning | Covariance of the result and the reference, finite. | As stated. |

- **Result:** List of [d; u_d; 2 u_d].
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is outside its limits. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(degree_of_equivalence);

print join( ' ', map { /^[a-z]/ ? $_ : sprintf '%.10g', $_ } degree_of_equivalence(1.514, 1.745, 4.742, 1.778, 0.088582) ), "\n";
```

```text
-3.228 2.455431734 4.910863468
```

- **Method:** It follows the Rust function of the same name.

### `degree_of_equivalence_to_weighted_mean`

**In plain words:** Gives the degree of equivalence of one result to the weighted mean of all results.

- **Call:** `my @result = degree_of_equivalence_to_weighted_mean($values, $uncertainties, $i);` Import it with `use Math::RiceMath::Gum qw(degree_of_equivalence_to_weighted_mean);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | list of numbers | see Meaning | Real vector of at least two finite values. | As stated. |
| `uncertainties` | list of numbers | see Meaning | Real vector of standard uncertainties, same length, each greater than 0. | As stated. |
| `i` | number | see Meaning | Integer index of the result, from 0 (zero), less than the number of values. | As stated. |

- **Result:** List of [d; u_d; 2 u_d].
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is outside its limits. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(degree_of_equivalence_to_weighted_mean);

print join( ' ', map { /^[a-z]/ ? $_ : sprintf '%.10g', $_ } degree_of_equivalence_to_weighted_mean([10, 12, 11], [0.5, 0.5, 0.5], 0) ), "\n";
```

```text
-1 0.4082482905 0.8164965809
```

- **Method:** It follows the Rust function of the same name.

### `en_number`

**In plain words:** Gives the En number from expanded uncertainties.

- **Call:** `my $result = en_number($x, $expanded_u_x, $x_ref, $expanded_u_ref);` Import it with `use Math::RiceMath::Gum qw(en_number);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | see Meaning | Result, finite. | As stated. |
| `expanded_u_x` | number | see Meaning | Expanded uncertainty of the result, at least 0. | As stated. |
| `x_ref` | number | see Meaning | Reference value, finite. | As stated. |
| `expanded_u_ref` | number | see Meaning | Expanded uncertainty of the reference, at least 0. | As stated. |

- **Result:** Unitless score.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is outside its limits. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(en_number);

print join( ' ', map { /^[a-z]/ ? $_ : sprintf '%.10g', $_ } en_number(10.3, 0.2, 10, 0.1) ), "\n";
```

```text
1.341640786
```

- **Method:** It follows the Rust function of the same name.

### `guard_band_simple`

**In plain words:** Gives a guard band width as a multiple of the expanded uncertainty.

- **Call:** `my $result = guard_band_simple($expanded_uncertainty, $multiplier);` Import it with `use Math::RiceMath::Gum qw(guard_band_simple);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `expanded_uncertainty` | number | see Meaning | Expanded uncertainty, at least 0. | As stated. |
| `multiplier` | number | see Meaning | Multiplier, finite. | As stated. |

- **Result:** Guard band width.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is outside its limits. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(guard_band_simple);

print join( ' ', map { /^[a-z]/ ? $_ : sprintf '%.10g', $_ } guard_band_simple(0.5, 1) ), "\n";
```

```text
0.5
```

- **Method:** It follows the Rust function of the same name.

### `measurement_capability_index`

**In plain words:** Gives the measurement capability index of a tolerance.

- **Call:** `my $result = measurement_capability_index($lower, $upper, $u);` Import it with `use Math::RiceMath::Gum qw(measurement_capability_index);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lower` | number | see Meaning | Lower tolerance limit, finite. | As stated. |
| `upper` | number | see Meaning | Upper tolerance limit, finite, above lower. | As stated. |
| `u` | number | see Meaning | Standard uncertainty, greater than 0. | As stated. |

- **Result:** Unitless index.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is outside its limits. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(measurement_capability_index);

print join( ' ', map { /^[a-z]/ ? $_ : sprintf '%.10g', $_ } measurement_capability_index(-2, 2, 0.5) ), "\n";
```

```text
2
```

- **Method:** It follows the Rust function of the same name.

### `nonconformance_probability`

**In plain words:** Gives the probability that the true value is outside the tolerance limits.

- **Call:** `my $result = nonconformance_probability($y, $u, $nu, $lower, $upper);` Import it with `use Math::RiceMath::Gum qw(nonconformance_probability);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | number | see Meaning | Measured value, finite. | As stated. |
| `u` | number | see Meaning | Standard uncertainty, greater than 0. | As stated. |
| `nu` | number | see Meaning | Degrees of freedom, greater than 0; Inf gives the normal distribution. | As stated. |
| `lower` | number | see Meaning | Lower tolerance limit. | As stated. |
| `upper` | number | see Meaning | Upper tolerance limit, above lower. | As stated. |

- **Result:** Probability in [0, 1].
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is outside its limits. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(nonconformance_probability);

print join( ' ', map { /^[a-z]/ ? $_ : sprintf '%.10g', $_ } nonconformance_probability(13.4, 1, 9**9**9, -2, 2) ), "\n";
```

```text
1
```

- **Method:** It follows the Rust function of the same name.

### `pairwise_degree_of_equivalence`

**In plain words:** Gives the degree of equivalence of two independent results.

- **Call:** `my @result = pairwise_degree_of_equivalence($x_i, $u_i, $x_j, $u_j);` Import it with `use Math::RiceMath::Gum qw(pairwise_degree_of_equivalence);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x_i` | number | see Meaning | First result, finite. | As stated. |
| `u_i` | number | see Meaning | Standard uncertainty of the first result, at least 0. | As stated. |
| `x_j` | number | see Meaning | Second result, finite. | As stated. |
| `u_j` | number | see Meaning | Standard uncertainty of the second result, at least 0. | As stated. |

- **Result:** List of [d; u_d; 2 u_d].
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is outside its limits. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(pairwise_degree_of_equivalence);

print join( ' ', map { /^[a-z]/ ? $_ : sprintf '%.10g', $_ } pairwise_degree_of_equivalence(1.514, 1.745, 4.742, 1.778) ), "\n";
```

```text
-3.228 2.491246475 4.98249295
```

- **Method:** It follows the Rust function of the same name.

### `producer_risk`

**In plain words:** Gives the producer risk of a measurement process.

- **Call:** `my $result = producer_risk($y0, $u0, $lower, $upper, $a_lower, $a_upper, $u_m);` Import it with `use Math::RiceMath::Gum qw(producer_risk);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y0` | number | see Meaning | Prior estimate of the value, finite. | As stated. |
| `u0` | number | see Meaning | Prior standard uncertainty, greater than 0. | As stated. |
| `lower` | number | see Meaning | Lower tolerance limit. | As stated. |
| `upper` | number | see Meaning | Upper tolerance limit, above lower. | As stated. |
| `a_lower` | number | see Meaning | Lower acceptance limit; NaN means no limit. | As stated. |
| `a_upper` | number | see Meaning | Upper acceptance limit; NaN means no limit. | As stated. |
| `u_m` | number | see Meaning | Standard uncertainty of the measurement, greater than 0. | As stated. |

- **Result:** Risk in [0, 1].
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is outside its limits. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(producer_risk);

print join( ' ', map { /^[a-z]/ ? $_ : sprintf '%.10g', $_ } producer_risk(0, 1, -2, 2, -2, 2, 0.5) ), "\n";
```

```text
0.04052675553
```

- **Method:** It follows the Rust function of the same name.

### `score_class`

**In plain words:** Withdrawn: no clear free source. Every call returns an error. See docs/WITHDRAWN.md.

- **Call:** `my $result = score_class($score, $kind);` Import it with `use Math::RiceMath::Gum qw(score_class);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `score` | number | see Meaning | Score, finite. | As stated. |
| `kind` | number | see Meaning | Integer: 0 En, 1 zeta, 2 z, 3 z prime. | As stated. |

- **Result:** Class: 0 satisfactory, 1 questionable, 2 unsatisfactory.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is outside its limits. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(score_class);

eval { score_class(2.5, 2); 1 } or print ref($@), "\n";
```

```text
Math::RiceMath::Gum::Error::NoValue
```

- **Method:** It follows the Rust function of the same name.

### `test_uncertainty_ratio`

**In plain words:** Gives the test uncertainty ratio of a tolerance.

- **Call:** `my $result = test_uncertainty_ratio($lower, $upper, $expanded_uncertainty);` Import it with `use Math::RiceMath::Gum qw(test_uncertainty_ratio);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lower` | number | see Meaning | Lower tolerance limit, finite. | As stated. |
| `upper` | number | see Meaning | Upper tolerance limit, finite, above lower. | As stated. |
| `expanded_uncertainty` | number | see Meaning | Expanded uncertainty, greater than 0. | As stated. |

- **Result:** Unitless ratio.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is outside its limits. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(test_uncertainty_ratio);

print join( ' ', map { /^[a-z]/ ? $_ : sprintf '%.10g', $_ } test_uncertainty_ratio(-2, 2, 0.5) ), "\n";
```

```text
4
```

- **Method:** It follows the Rust function of the same name.

### `z_prime_score`

**In plain words:** Gives the z prime score of a result.

- **Call:** `my $result = z_prime_score($x, $assigned, $sigma_pt, $u_assigned);` Import it with `use Math::RiceMath::Gum qw(z_prime_score);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | see Meaning | Result, finite. | As stated. |
| `assigned` | number | see Meaning | Assigned value, finite. | As stated. |
| `sigma_pt` | number | see Meaning | Standard deviation for proficiency assessment, greater than 0. | As stated. |
| `u_assigned` | number | see Meaning | Standard uncertainty of the assigned value, at least 0. | As stated. |

- **Result:** Unitless score.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is outside its limits. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(z_prime_score);

print join( ' ', map { /^[a-z]/ ? $_ : sprintf '%.10g', $_ } z_prime_score(1.514, 4.742, 1.745, 1.778) ), "\n";
```

```text
-1.295736906
```

- **Method:** It follows the Rust function of the same name.

### `z_score`

**In plain words:** Gives the z score of a result.

- **Call:** `my $result = z_score($x, $assigned, $sigma_pt);` Import it with `use Math::RiceMath::Gum qw(z_score);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | see Meaning | Result, finite. | As stated. |
| `assigned` | number | see Meaning | Assigned value, finite. | As stated. |
| `sigma_pt` | number | see Meaning | Standard deviation for proficiency assessment, greater than 0. | As stated. |

- **Result:** Unitless score.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is outside its limits. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(z_score);

print join( ' ', map { /^[a-z]/ ? $_ : sprintf '%.10g', $_ } z_score(1.514, 4.742, 1.745) ), "\n";
```

```text
-1.849856734
```

- **Method:** It follows the Rust function of the same name.

### `zeta_score`

**In plain words:** Gives the zeta score of a result.

- **Call:** `my $result = zeta_score($x, $u_x, $x_ref, $u_ref);` Import it with `use Math::RiceMath::Gum qw(zeta_score);`.
- **Single precision:** put `local $Math::RiceMath::Gum::Combine::PRECISION = 32;` before the call. The port then rounds each step to 32 bits.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | see Meaning | Result, finite. | As stated. |
| `u_x` | number | see Meaning | Standard uncertainty of the result, at least 0. | As stated. |
| `x_ref` | number | see Meaning | Reference value, finite. | As stated. |
| `u_ref` | number | see Meaning | Standard uncertainty of the reference, at least 0. | As stated. |

- **Result:** Unitless score.
- **Errors:**
- `Math::RiceMath::Gum::Error::InvalidInput` (fields `name`, `reason`): cause: an input is outside its limits. Correct the input that `name` gives, and call again.
- `Math::RiceMath::Gum::Error::NoValue` (field `reason`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite.
- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::Gum qw(zeta_score);

print join( ' ', map { /^[a-z]/ ? $_ : sprintf '%.10g', $_ } zeta_score(1.514, 1.745, 4.742, 1.778) ), "\n";
```

```text
-1.295736906
```

- **Method:** It follows the Rust function of the same name.

## Errors

Calls throw objects of a class under `Math::RiceMath::Gum::Error`. Catch them with `eval`, copy `$@` at once, and test `ref` before you call `->isa`, as the second program of Quick start does.

| Class | Fields | Meaning |
|---|---|---|
| `Math::RiceMath::Gum::Error::InvalidInput` | `name`, `reason` | The input is outside its domain, is not finite where that is not allowed, or a buffer has the wrong length. `name` names the input. |
| `Math::RiceMath::Gum::Error::NoValue` | `reason` | The inputs are valid, but the result does not exist or the variance is negative. |
| `Math::RiceMath::Gum::Error::NoConvergence` | `reason` | An iterative calculation or sampler reached its limit. |

All three have the methods `kind` and `message`, and they give their message when you print them.

- A standard uncertainty is finite and not negative. A list for propagation is not empty and has the same length as its partner lists.
- A probability is greater than 0 and less than 1.
- Student t calls need finite degrees of freedom greater than 0. Coverage calls also take positive infinity.
- A correlation matrix is symmetric with 1 on the diagonal. A covariance matrix is symmetric with no negative value on the diagonal. The checks do not prove that a matrix is positive semidefinite.
- A budget with correlations needs infinite degrees of freedom for all inputs.

## Number types

- A number is a Perl number (a 64-bit float). Counts and indexes are Perl integers.
- A list is an array reference. A matrix is a flat array reference, row by row.
- A record is a blessed hash reference. Its fields are in the Result line of each function.
- The default precision is 64 bits. To use the port's rounded 32-bit path for one block, write `local $Math::RiceMath::Gum::Combine::PRECISION = 32;`.
- A random word is an unsigned 64-bit integer. Give a large word as an integer string, so that it does not go through a float.
- A model is `Math::RiceMath::Gum::Model->new( eval => sub { ... } )`. Its callback takes an array reference of numbers that can carry derivatives. Use the operators `+ - * /` and the methods `sqrt`, `exp`, `ln`, `sin`, `cos` and `powi`. Do not turn the values into plain numbers if you need derivatives.
- A distribution is `Math::RiceMath::Gum::Distribution->new( kind => ..., ... )`. The kinds and fields are: `normal` (`mean`, `standard_deviation`), `rectangular` and `arcsine` (`lower`, `upper`), `triangular` (`lower`, `mode`, `upper`) and `student_t` (`mean`, `scale`, `degrees_of_freedom`).
- A random source is `Math::RiceMath::Gum::RandomSource->new( next_u64 => sub { ... } )`. The library has no random generator: you give one.
- The unit is yours. An uncertainty has the unit of its quantity. A correlation and a probability have no unit. A covariance has the product of the units.

## Accuracy

The port follows the mathematics and the order of operations of the Rust code of this library. The tests compare it with reference results that a separate program made with high-precision arithmetic, in both precision modes. Perl uses its own number operations and the POSIX functions, not the Rust `libm`. So do not expect the same last bits for the transcendental functions on every platform. Every result is inside the tolerance of its reference row. The tests do not record one single largest error.

## Release notes

Newest first. Only what a user of Perl can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-gum/blob/main/CHANGELOG.md).

- **Unreleased, in the repository:** the Perl port is pure Perl with no outside dependency. The fixed and adaptive Monte Carlo drivers are missing. Sampling and summaries of values that you make yourself work.
- **Rust crate 0.1.1 and 0.1.0 (2026-12-08):** the results that the Perl functions follow. The functions and results of the two are the same.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-gum/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

The port runs without a compiler, a C library, or a Rust toolchain. Its runtime
uses only Perl core modules. It follows the Rust mathematics and operation order;
the gate replays generated reference values for both precision modes.
It uses Perl's numeric operations and POSIX functions, rather than Rust's `libm`,
so do not assume identical bits for transcendental results across platforms.

Run `tools/gate.sh` from the repository root; success ends with `GATE GREEN`.
Its Perl steps check syntax and POD, run `perlcritic --profile perl/.perlcriticrc`
at severity 3, compare `perltidy --profile=perl/.perltidyrc -st` with each source,
and run `prove -I perl/lib -r perl/t`. Optional tools and an unavailable
`Test2::V0` are reported as skipped by the gate.

Lint exceptions use exactly `## no critic (Policy::Name) -- reason` on the smallest
relevant item. Do not use unrestricted suppressions.

`perl/t/20-docs.t` checks the example source, its exact output (with document line
numbers on mismatch), and a table row for every opt-in export.
`perl/t/21-dist.t` copies the dist to a temporary directory outside the checkout,
checks MANIFEST completeness, runs `perl Makefile.PL`, `make distcheck`, and
`make dist`, then checks the tarball includes the example and both new tests.
It skips with a reason if `make` is absent, has a 50-second limit, and removes its
temporary copy on exit. No archive or Makefile is created in the checkout.

## Conformity and comparison

Perl has all conformity and comparison functions of the C library. Each one has a section in the list above. A function with a short result returns a list; the section names the order. Pass the rule of `conformity_decision` and the kind of `score_class` as integers.
