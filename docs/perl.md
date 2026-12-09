# Perl

## Status

`Math::RiceMath::Gum` version 0.1.1 is a pure-Perl port in `perl/`.
It is not on CPAN. The distribution is licensed MIT OR Apache-2.0.
The table below describes the implemented Perl exports; fixed and adaptive
Monte Carlo driver functions are not available in this checkout. Sampling and
summaries of caller-generated Monte Carlo values are available.

## Why this route

The port runs without a compiler, a C library, or a Rust toolchain. Its runtime
uses only Perl core modules. It follows the Rust mathematics and operation order;
the gate replays generated reference values for both precision modes.
It uses Perl's numeric operations and POSIX functions, rather than Rust's `libm`,
so do not assume identical bits for transcendental results across platforms.

## Setup

Use Perl 5.20 or later with 64-bit integers for random words. From the repository
root, run the example directly:

```sh
perl perl/examples/example.pl
```

For a program in another directory, add the checkout's `perl/lib` directory to
`PERL5LIB`, or pass `-I /path/to/checkout/perl/lib` to Perl. Imports are opt-in:
`use Math::RiceMath::Gum qw(combined_standard_uncertainty);`.

To install a local copy, from `perl/` run `perl Makefile.PL INSTALL_BASE=/path/to/local`
and `make install`, then include `/path/to/local/lib/perl5` in `PERL5LIB`.
Tests need `Test2::V0`, which is a test dependency, not a runtime dependency.
The fixture and documentation tests run from the full repository checkout.

## API

All functions below can be imported from `Math::RiceMath::Gum`.
Argument order is positional. `[]` means an array reference, not a Perl list;
matrices are flat arrays in row-major order. Buffers must already have the
required length. Output arguments are modified in place. Successful scalar
functions return a number; record results are blessed hash references with the
fields listed below. `undef` is the optional correlation matrix in a budget.

The default precision is 64 bits. To select the port's rounded 32-bit path for a
lexical operation, set `local $Math::RiceMath::Gum::Combine::PRECISION = 32`.
Units belong to the caller: uncertainties have their quantity's units,
correlations and probabilities are dimensionless, and covariance has product units.

| Function | Arguments | Result and output buffers |
|---|---|---|
| `combined_standard_uncertainty` | `c[]`, `u[]` | Combined uncertainty of independent inputs |
| `combined_standard_uncertainty_correlated` | `c[]`, `u[]`, `r[]` | Combined uncertainty with correlation matrix |
| `combined_standard_uncertainty_covariance` | `c[]`, `v[]` | Combined uncertainty with covariance matrix |
| `output_covariance` | `c[]`, `m`, `v[]`, `out[]` | No return value; writes `m*m` output covariances; `c` has `m` rows of input sensitivities |
| `output_correlation` | `u_y[]`, `m`, `out[]` | No return value; reads the `m*m` covariance matrix `u_y` and writes correlations to `out` |
| `sensitivity_coefficients` | `model`, `x[]`, `work[]`, `c[]` | Model value; writes `n` sensitivities and uses `n` work entries |
| `mixed_derivatives` | `model`, `x[]`, `i`, `j`, `work[]` | Derivatives record; zero-based input directions, `n` work entries |
| `second_order_standard_uncertainty` | `model`, `x[]`, `u[]`, `work[]` | Second-order uncertainty for independent normal inputs; `n` work entries |
| `normal_cdf` | `z` | Standard normal lower-tail probability |
| `normal_quantile` | `p` | Standard normal quantile |
| `student_t_cdf` | `t`, `nu` | Student t lower-tail probability |
| `student_t_quantile` | `p`, `nu` | Student t quantile |
| `coverage_factor` | `p`, `nu` | Two-sided coverage factor; infinite `nu` selects normal coverage |
| `expanded_uncertainty` | `u_c`, `p`, `nu` | Combined uncertainty times coverage factor |
| `coverage_probability` | `k`, `nu` | Probability within the symmetric interval |
| `coverage_factor_trapezoidal` | `p`, `beta` | Symmetric trapezoidal coverage factor |
| `coverage_probability_trapezoidal` | `k`, `beta` | Symmetric trapezoidal coverage probability |
| `coverage_factor_arcsine` | `p` | Symmetric arcsine coverage factor |
| `coverage_region_probability` | `k`, `m` | Normal coverage-region probability for `m` outputs |
| `coverage_region_factor` | `p`, `m` | Normal coverage-region radius for `m` outputs |
| `effective_degrees_of_freedom` | `c[]`, `u[]`, `nu[]` | Independent Welch-Satterthwaite degrees of freedom |
| `type_b_degrees_of_freedom` | `relative_uncertainty` | Type B degrees of freedom; zero gives positive infinity |
| `type_b_rectangular` | `half_width` | Rectangular standard uncertainty |
| `type_b_triangular` | `half_width` | Symmetric triangular standard uncertainty |
| `type_b_arcsine` | `half_width` | Arcsine standard uncertainty |
| `type_b_trapezoidal` | `half_width`, `beta` | Trapezoidal standard uncertainty; `beta` is the inner/outer half-width ratio |
| `type_b_curvilinear_trapezoidal` | `half_width`, `d` | Curvilinear trapezoidal standard uncertainty; `d` is the boundary variation half-width |
| `uncertainty_budget` | `model`, `x[]`, `u[]`, `nu[]`, `r[]` or `undef`, `p`, `work[]`, `c[]` | Budget record; writes `n` sensitivities; `n` work entries |
| `uncertainty_contributions` | `c[]`, `u[]`, `out[]` | Combined uncertainty; writes `n` absolute contributions |
| `contribution_shares` | `c[]`, `u[]`, `out[]` | Combined uncertainty; writes `n` fractions of total variance |
| `relative_uncertainty_power_model` | `p[]`, `x[]`, `u[]` | Relative uncertainty for independent power-model inputs; `p` holds exponents |
| `uniform_open` | `bits` | Uniform variate strictly inside `(0,1)` from a 64-bit unsigned word |
| `sample` | `distribution`, `rng` | One draw using a caller-owned random source |
| `type_a_evaluation` | `values[]` | Type A record for at least two observations |
| `type_a_covariance_of_means` | `x[]`, `y[]` | Covariance of two paired sample means |
| `type_a_correlation` | `x[]`, `y[]` | Correlation of paired observations |
| `mc_summary` | `values[]`, `p` | Monte Carlo summary record; sorts values in place |
| `gum_validation` | `y`, `u_expanded`, `low`, `high`, `u_mc`, `significant_digits` | Validation record; significant digits from 1 to 6 |
| `mc_multivariate_summary` | `values[]`, `m`, `estimate[]`, `covariance[]` | No return value; writes `m` means and `m*m` sample covariances; values hold trial rows |
| `mc_coverage_region_factor` | `values[]`, `m`, `estimate[]`, `covariance[]`, `p`, `work[]` | Empirical region radius; work length is `m*m + number_of_trials` |

Record fields:

- Budget: `y`, `combined_standard_uncertainty`, `effective_degrees_of_freedom`,
  `coverage_factor`, `expanded_uncertainty`.
- Type A: `mean`, `standard_deviation`, `standard_uncertainty`, `degrees_of_freedom`.
  Its standard uncertainty is the uncertainty of the mean.
- Monte Carlo summary: `mean`, `standard_uncertainty`, `symmetric_low`,
  `symmetric_high`, `shortest_low`, `shortest_high`. Its standard uncertainty is
  the sample standard deviation of the model values.
- Validation: `d_low`, `d_high`, `delta`, `passed` (1 or 0).
- Derivatives: `value`, `d_i`, `d_j`, `d_ii`, `d_ij`, `d_jj`, `d_iii`, `d_iij`, `d_ijj`, `d_jjj`.

Supporting classes live under `Math::RiceMath::Gum::` and load with the root module:

| Class / method | Arguments | Result |
|---|---|---|
| `Scalar->new` | `value => number` | Scalar object |
| `Scalar->constant` | number | Constant scalar |
| `Dual->new` | `value => number, derivative => number` | First-order dual number |
| `Jet->new` | `coefficients => arrayref` (10 entries) | Third-order two-direction jet |
| `Dual->constant`, `Jet->constant` | number | Constant of that class |
| `Scalar`, `Dual`, `Jet`: `value` | none | Numeric value |
| `Scalar`, `Dual`, `Jet`: `sqrt`, `exp`, `ln`, `sin`, `cos` | none | Same class with the operation applied |
| `Scalar`, `Dual`, `Jet`: `powi` | integer exponent | Same class raised to that power |
| `Model->new` | `eval => coderef` | Model; callback takes an array reference of scalars |
| `Model->eval` | scalar array reference | Model result |
| `Distribution->new` | `kind => string`, parameter pairs | Distribution record |
| `RandomSource->new` | `next_u64 => coderef` | Random source |
| `RandomSource->next_u64` | none | Caller callback's next unsigned 64-bit word |
| `Budget->new`, `Derivatives->new` | field/value pairs | Record |
| `Summary::TypeA->new`, `Summary::McSummary->new`, `Summary::GumValidation->new` | field/value pairs | Summary record |

Models use overloaded arithmetic and scalar methods, for example
`Math::RiceMath::Gum::Model->new(eval => sub { $_[0][0] * $_[0][1] })`.
The same callback is evaluated with scalar, dual, or jet inputs. Do not coerce
them to ordinary numbers if derivatives are needed.

Distribution kinds and fields are `normal` (`mean`, `standard_deviation`),
`rectangular` and `arcsine` (`lower`, `upper`), `triangular` (`lower`, `mode`,
`upper`), and `student_t` (`mean`, `scale`, `degrees_of_freedom`). Supply large
random words as integer strings to avoid conversion through floating point.
The library supplies no random generator. Sampling uses Box-Muller and
Marsaglia-Tsang gamma draws or inverse distribution functions.

## Errors

Calls throw objects derived from `Math::RiceMath::Gum::Error`. Catch with `eval`,
copy `$@` immediately, and check `ref` before calling `->isa`, as the example does.
`InvalidInput` has `name` and `reason`; `NoValue` and `NoConvergence` have `reason`.
All three expose `kind` and `message`, and stringify to their message.

| Class suffix | Meaning |
|---|---|
| `InvalidInput` | Invalid domain, nonfinite input where prohibited, or wrong buffer length |
| `NoValue` | Valid inputs have no representable result, or give a negative variance |
| `NoConvergence` | An iterative calculation or sampler exhausted its limit |

Standard uncertainties are finite and nonnegative. Propagation vectors must be
nonempty and match in length. Probabilities are strictly between zero and one.
Student t calls require finite positive degrees of freedom; coverage calls also
accept positive infinity. Correlation matrices are symmetric with unit diagonal.
Covariance matrices are symmetric with nonnegative diagonal. These checks do not
certify positive semidefiniteness. Budgets with correlations require infinite
input degrees of freedom. Consult the module POD and repository specs for the
remaining input domains.

## Lint and tests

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

## Example

This script uses five modules and catches a domain error. Run it as shown in Setup.
The test keeps this block identical to `perl/examples/example.pl`.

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
