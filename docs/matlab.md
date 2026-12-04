# MATLAB and Octave

## Status

The local `ricemath.gum` namespace calls the Rust core through one MEX gateway
and the C static library. It is not published to Octave Forge or File Exchange.
Octave 8 or later is required for the package. The archive contains a binary
for the platform and Octave ABI used to build it; rebuild for another platform.

## Build with Octave

Run from the repository root with Rust, Python 3, Octave and `mkoctfile` installed.
Python is needed only to generate/check bindings and build the package index.
These are the gate's compilation commands, with its CPU limit:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-gum-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_gum_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_gum_mex.mex
```

In Octave, from the same root:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
run('matlab/examples/example.m');
addpath('matlab/pkg');
archive = build_pkg(fullfile(tempdir(), 'ricemath-gum-package'), ...
                    fullfile(pwd(), 'target/matlab/ricemath_gum_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-gum');
```

`build_pkg(out_dir, mex_file)` returns
`out_dir/ricemath-gum-0.1.0.tar.gz`. Use an output directory outside the checkout.
Staging is temporary under that directory and is removed on success or failure.
It includes the handwritten source, generated namespace, prebuilt MEX,
DESCRIPTION, an INDEX made from `gen_mex.py --list`, and both licences
(`COPYING` also contains the MIT licence for Octave's installer).
Installation uses Octave's selected local prefix; choose `pkg prefix` and
`pkg local_list` first to install into an isolated location. Remove the three
checkout paths before using the installed package to avoid shadowing it.
Use `pkg unload ricemath-gum` and `pkg uninstall -local ricemath-gum` to remove it.

## Build with MATLAB

First build the static C library as above. For Linux, from MATLAB at the root:

```matlab
mex('-R2018a', 'CFLAGS=$CFLAGS -std=c99', '-Icapi/include', ...
    '-Imatlab/src', '-Imatlab/generated', 'matlab/src/mex_core.c', ...
    'target/release/libricemath_gum_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_gum_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Use the corresponding compiler and static library on other platforms.
MATLAB and its licence are not available to the gate; this build is not
gate-tested. MATLAB `checkcode` is an owner step (D54). The Octave package
builder is for Octave; MATLAB uses the source paths and its own MEX binary.

## API

Use `result = ricemath.gum.function_name(arguments)` or
`[result, err] = ricemath.gum.function_name(arguments)`.
On success, `err` is empty. A C failure throws in the one-output form.
In the two-output form it returns an empty result and a detail struct:
`status`, `kind_name`, `field`, `reason`, `set`, `position`, `message`.
Position is the zero-based C argument position, including lengths and contexts,
or empty when absent. Optional `expected`, `found`, `index`,
`expected_value`, `found_value` appear only when their mask bits are set.
Current C errors have `set = 0`. No shared error state is stored.

Identifiers are `ricemath:gum:invalid_input`, `ricemath:gum:no_value`,
`ricemath:gum:no_convergence`, `ricemath:gum:null_pointer`,
`ricemath:gum:panic`, and `ricemath:gum:unknown_error`.
Gateway shape/type/arity errors throw `ricemath:gum:invalid_input` even with two
outputs. Messages include the C reason and, for invalid input, the core field.
See [C error details](c-api.md#status-and-error-details).

Real full `double` inputs select f64. Any numeric `single` input selects f32
and numeric outputs are single. All other numeric inputs are converted to
that precision; integer bits, random seeds and model selectors remain `uint64`.
A trailing `'single'` selects f32 explicitly, including
`ricemath.gum.uniform_open(bits, 'single')`.
Scalar APIs broadcast compatible array dimensions. Slice APIs accept row or
column vectors, without broadcasting; flatten matrices in row-major order
(e.g. `reshape(A.', [], 1)`). Returned buffers are owned column copies;
inputs are not changed.

Each row below names the double C export. Except `version`, append `_f32`
for the single C export; the MATLAB name stays the same. Arguments are in
call order. C lengths, output pointers and workspace sizes are managed by
the gateway. In rows with a struct, `out` contains the primary numeric result.

| C export | MATLAB call and arguments | Result / fields |
|---|---|---|
| `rm_gum_combined_standard_uncertainty` | `ricemath.gum.combined_standard_uncertainty(c, u)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_combined_standard_uncertainty_correlated` | `ricemath.gum.combined_standard_uncertainty_correlated(c, u, r)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_combined_standard_uncertainty_covariance` | `ricemath.gum.combined_standard_uncertainty_covariance(c, v)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_contribution_shares` | `ricemath.gum.contribution_shares(c, u)` | struct: out (combined uncertainty), contributions |
| `rm_gum_coverage_factor` | `ricemath.gum.coverage_factor(p, nu)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_coverage_factor_arcsine` | `ricemath.gum.coverage_factor_arcsine(p)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_coverage_factor_trapezoidal` | `ricemath.gum.coverage_factor_trapezoidal(p, beta)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_coverage_probability` | `ricemath.gum.coverage_probability(k, nu)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_coverage_probability_trapezoidal` | `ricemath.gum.coverage_probability_trapezoidal(k, beta)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_coverage_region_factor` | `ricemath.gum.coverage_region_factor(p, m)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_coverage_region_probability` | `ricemath.gum.coverage_region_probability(k, m)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_effective_degrees_of_freedom` | `ricemath.gum.effective_degrees_of_freedom(c, u, nu)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_expanded_uncertainty` | `ricemath.gum.expanded_uncertainty(u_c, p, nu)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_gum_validation` | `ricemath.gum.gum_validation(y, u_expanded, low, high, u_mc, significant_digits)` | column [lower_difference; upper_difference; numerical_tolerance; valid] |
| `rm_gum_mc_coverage_region_factor` | `ricemath.gum.mc_coverage_region_factor(values, m, estimate, covariance, p)` | struct: out (factor), work |
| `rm_gum_mc_multivariate_summary` | `ricemath.gum.mc_multivariate_summary(values, m)` | struct: out (zero status slot), estimate, covariance |
| `rm_gum_mc_summary` | `ricemath.gum.mc_summary(values, p)` | struct: out = [mean; standard_uncertainty; symmetric_low; symmetric_high; shortest_low; shortest_high], values (sorted copy) |
| `rm_gum_mixed_derivatives` | `ricemath.gum.mixed_derivatives(model, x, i, j)` | column [value; d_i; d_j; d_ii; d_ij; d_jj; d_iii; d_iij; d_ijj; d_jjj] |
| `rm_gum_monte_carlo_adaptive` | `ricemath.gum.monte_carlo_adaptive(model, inputs, rng, p, significant_digits, values)` | struct: out = [mean; standard_uncertainty; symmetric_low; symmetric_high; shortest_low; shortest_high; trials; batches; numerical_tolerance], x, values |
| `rm_gum_monte_carlo_fixed` | `ricemath.gum.monte_carlo_fixed(model, inputs, rng, p, values)` | struct: out = [mean; standard_uncertainty; symmetric_low; symmetric_high; shortest_low; shortest_high], x, values |
| `rm_gum_monte_carlo_fixed_correlated` | `ricemath.gum.monte_carlo_fixed_correlated(model, mean, v, rng, p, values)` | struct: out = [mean; standard_uncertainty; symmetric_low; symmetric_high; shortest_low; shortest_high], work, x, values |
| `rm_gum_normal_cdf` | `ricemath.gum.normal_cdf(z)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_normal_quantile` | `ricemath.gum.normal_quantile(p)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_output_correlation` | `ricemath.gum.output_correlation(u_y, m)` | struct: out (zero status slot), correlation |
| `rm_gum_output_covariance` | `ricemath.gum.output_covariance(c, m, v)` | struct: out (zero status slot), covariance |
| `rm_gum_relative_uncertainty_power_model` | `ricemath.gum.relative_uncertainty_power_model(p, x, u)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_sample` | `ricemath.gum.sample(distribution, rng)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_second_order_standard_uncertainty` | `ricemath.gum.second_order_standard_uncertainty(model, x, u)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_sensitivity_coefficients` | `ricemath.gum.sensitivity_coefficients(model, x)` | struct: out (model value), c |
| `rm_gum_student_t_cdf` | `ricemath.gum.student_t_cdf(t, nu)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_student_t_quantile` | `ricemath.gum.student_t_quantile(p, nu)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_type_a_correlation` | `ricemath.gum.type_a_correlation(x, y)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_type_a_covariance_of_means` | `ricemath.gum.type_a_covariance_of_means(x, y)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_type_a_evaluation` | `ricemath.gum.type_a_evaluation(values)` | column [mean; sample_standard_deviation; standard_uncertainty; degrees_of_freedom] |
| `rm_gum_type_b_arcsine` | `ricemath.gum.type_b_arcsine(half_width)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_type_b_curvilinear_trapezoidal` | `ricemath.gum.type_b_curvilinear_trapezoidal(half_width, d)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_type_b_degrees_of_freedom` | `ricemath.gum.type_b_degrees_of_freedom(relative_uncertainty)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_type_b_rectangular` | `ricemath.gum.type_b_rectangular(half_width)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_type_b_trapezoidal` | `ricemath.gum.type_b_trapezoidal(half_width, beta)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_type_b_triangular` | `ricemath.gum.type_b_triangular(half_width)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_uncertainty_budget` | `ricemath.gum.uncertainty_budget(model, x, u, nu, r, p)` | struct: out = [estimate; combined_standard_uncertainty; effective_degrees_of_freedom; coverage_factor; expanded_uncertainty], c |
| `rm_gum_uncertainty_contributions` | `ricemath.gum.uncertainty_contributions(c, u)` | struct: out (combined uncertainty), contributions |
| `rm_gum_uniform_open` | `ricemath.gum.uniform_open(bits)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_version` | `ricemath.gum.version()` | version string |

Probabilities and factors are dimensionless. Uncertainties use the quantity's
unit; covariance has products of units. See [the C API](c-api.md) for input
domains, distribution tags and layouts. `version()` has one output and no errors.

Distribution inputs are 4-by-n columns `[a; b; c; kind]`: tags 1 to 5 mean
normal, rectangular, triangular, arcsine and Student t respectively.
Numeric Monte Carlo model selectors `uint64(0/1/2)` mean sum, product and
sum of squares. A uint64 random seed selects call-local SplitMix64; alternatively
supply a no-argument callback returning one uint64 word. `uniform_open` consumes
uint64 bits directly.

Model callbacks receive a 2-by-n matrix for dual differentiation, a 10-by-n
matrix for jets, or the input column for ordinary Monte Carlo. Return all
Taylor coefficients for differentiation: value, i, j, ii/2, ij, jj/2,
iii/6, iij/2, ijj/2, jjj/6 for jets; value and first coefficient for duals.
For example, `@(x) sum(x, 2)` implements a sum in either representation.
Indices `i`, `j` are zero-based. Monte Carlo `values` controls trial count
or adaptive capacity; workspace and other output buffers are automatic.

## Bits

The gateway delegates calculations to the C library and Rust core; transcendental
math uses libm. For equal converted inputs and callback results, outputs preserve
the core's f64 or f32 bits. Use `typecast` for comparison; `%.12g` in the example
is display rounding, not a bit comparison. Arithmetic inside user MATLAB callbacks
is the caller's responsibility. The replay test compares every native fixture
record by bits, status and core field name, in both precisions. Fixture values
are generated, never typed into tests.

## Lint and tests

Run `tools/gate.sh` from the root; its final line must be `GATE GREEN`.
The MATLAB steps check generated files with
`python3 -I tools/matlab/gen_mex.py --check`, run MISS_HIT
`mh_style matlab/`, `mh_lint matlab/`, `mh_metric --ci matlab/` when installed,
and lint the gateway C with GCC, clang-tidy and cppcheck when installed.
Exceptions use only `% mh:ignore_style -- <reason>` or
`%| pragma Justify(mh_metric, "<metric>", "<reason>");`.

The gate builds the MEX, writes native fixture results, and runs:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-gum-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_GUM_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`matlab/tests/run_tests.m` discovers every `test_*.m` and runs its `%!test`
blocks. `test_docs.m` checks the script, each output line (reporting its number),
and every function from `--list`; a drift case proves that comparison fails.
`test_pkg.m` builds under a temporary directory and installs, loads, calls,
and uninstalls in a child Octave process with temporary prefixes and package
lists. Cleanup removes the temporary tree. New tests run in under one minute.

## Example

The following script is [matlab/examples/example.m](../matlab/examples/example.m).

<!-- checked example -->
```matlab
% Example of measurement uncertainty with the local MATLAB/Octave binding.
% Copyright (c) 2026 Kevin J. Rice
combined = ricemath.gum.combined_standard_uncertainty([3, 2], [0.1, 0.2]);
fprintf('Combined uncertainty: %.12g\n', combined);
fprintf('Normal probability: %.12g\n', ricemath.gum.normal_cdf(1));
fprintf('Coverage factor: %.12g\n', ricemath.gum.coverage_factor(0.95, Inf));
evaluation = ricemath.gum.type_a_evaluation([1, 2, 3]);
fprintf('Mean and standard uncertainty: %.12g %.12g\n', evaluation(1), evaluation(3));
fprintf('Rectangular uncertainty: %.12g\n', ricemath.gum.type_b_rectangular(2));
[result, problem] = ricemath.gum.normal_quantile(-1);
fprintf('Error: %s (%s), empty result: %.12g\n', ...
        problem.kind_name, problem.field, isempty(result));
```

<!-- expected output of matlab/examples/example.m -->
```text
Combined uncertainty: 0.5
Normal probability: 0.841344746069
Coverage factor: 1.95996398454
Mean and standard uncertainty: 2 0.57735026919
Rectangular uncertainty: 1.15470053838
Error: invalid_input (p), empty result: 1
```
