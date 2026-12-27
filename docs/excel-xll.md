# Excel XLL

This page holds the install steps and the technical text of the XLL add-in. The main Excel page, with every function, its inputs, errors and examples, is [docs/excel.md](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md). That page also tells you which add-in to choose: the Office add-in works on the web, Mac and Windows; the XLL works in 64-bit Excel for Windows only and needs no web server.

## Status

The XLL supports **64-bit Excel for Windows only**. It is not signed and not
published. Owner decision D55: the add-in is never code-signed. There is no
signing step or certificate placeholder in the build.

## Which route

Use the Office.js add-in where it is available: Excel on the web, Mac and
Windows. The XLL runs in Windows desktop Excel, needs no web server and is the
faster route for large sheets because calls stay in the native process. No
performance ratio is promised. Both routes register the same `GUM.<ID>` names:
load only one route at a time. Their argument encodings can differ, especially
for random seeds and distributions; use this guide for the XLL.

## Functions

Every name below is registered by the XLL. All calculations use double
precision and the C library; the XLL contains no numerical formulas.

Units are chosen by the caller. In the table, `x`, `u`, observations and bounds
have input quantity units; `c` has output units divided by input units; `v`
has input-unit products and `r` is unitless. `p` is a unitless probability
strictly between zero and one; `k`, `beta`, degrees of freedom `nu`, dimensions,
indices, counts and model ids are unitless. `beta` is the top/base half-width
ratio in `[0,1]`. `u_c` and model values have output units. Uncertainties are
nonnegative. Coverage functions accept positive infinite `nu` for normal
coverage; the Student t functions require finite positive `nu`.

Ranges flatten row by row; array lengths must match the C API. Matrices use
row-major order. There are at most 64 model inputs and 1,048,576 cells per input
range or trial buffer. Array results spill into adjacent cells. Output covariance
returns an `m` by `m` array; output correlation returns its row-major entries in
one row. Other record results are one row in the field order below.

| Excel name | Arguments in order (units as defined above) | C function |
|---|---|---|
| `GUM.COMBINED_STANDARD_UNCERTAINTY` | `c[], u[]` | `rm_gum_combined_standard_uncertainty` |
| `GUM.COMBINED_STANDARD_UNCERTAINTY_CORRELATED` | `c[], u[], r[]` | `rm_gum_combined_standard_uncertainty_correlated` |
| `GUM.COMBINED_STANDARD_UNCERTAINTY_COVARIANCE` | `c[], v[]` | `rm_gum_combined_standard_uncertainty_covariance` |
| `GUM.OUTPUT_COVARIANCE` | `c[]` (m by n), `m`, `v[]` (n by n) | `rm_gum_output_covariance` |
| `GUM.NORMAL_CDF` | `z` (unitless normal variate) | `rm_gum_normal_cdf` |
| `GUM.NORMAL_QUANTILE` | `p` | `rm_gum_normal_quantile` |
| `GUM.COVERAGE_FACTOR_ARCSINE` | `p` | `rm_gum_coverage_factor_arcsine` |
| `GUM.TYPE_B_DEGREES_OF_FREEDOM` | relative uncertainty of standard uncertainty (unitless) | `rm_gum_type_b_degrees_of_freedom` |
| `GUM.TYPE_B_RECTANGULAR` | half-width (input units) | `rm_gum_type_b_rectangular` |
| `GUM.TYPE_B_TRIANGULAR` | half-width (input units) | `rm_gum_type_b_triangular` |
| `GUM.TYPE_B_ARCSINE` | half-width (input units) | `rm_gum_type_b_arcsine` |
| `GUM.STUDENT_T_CDF` | `t` (unitless variate), `nu` | `rm_gum_student_t_cdf` |
| `GUM.STUDENT_T_QUANTILE` | `p, nu` | `rm_gum_student_t_quantile` |
| `GUM.COVERAGE_FACTOR` | `p, nu` | `rm_gum_coverage_factor` |
| `GUM.COVERAGE_PROBABILITY` | `k, nu` | `rm_gum_coverage_probability` |
| `GUM.COVERAGE_FACTOR_TRAPEZOIDAL` | `p, beta` | `rm_gum_coverage_factor_trapezoidal` |
| `GUM.COVERAGE_PROBABILITY_TRAPEZOIDAL` | `k, beta` | `rm_gum_coverage_probability_trapezoidal` |
| `GUM.TYPE_B_TRAPEZOIDAL` | half-width (input units), `beta` | `rm_gum_type_b_trapezoidal` |
| `GUM.TYPE_B_CURVILINEAR_TRAPEZOIDAL` | half-width, spread (both input units; spread in [0, half-width]) | `rm_gum_type_b_curvilinear_trapezoidal` |
| `GUM.EXPANDED_UNCERTAINTY` | `u_c, p, nu` | `rm_gum_expanded_uncertainty` |
| `GUM.COVERAGE_REGION_PROBABILITY` | `k, m` (positive integer dimension) | `rm_gum_coverage_region_probability` |
| `GUM.COVERAGE_REGION_FACTOR` | `p, m` (positive integer dimension) | `rm_gum_coverage_region_factor` |
| `GUM.UNIFORM_OPEN` | raw word bits (unitless double; see below) | `rm_gum_uniform_open` |
| `GUM.TYPE_A_EVALUATION` | observations[] (input units) | `rm_gum_type_a_evaluation` |
| `GUM.MC_SUMMARY` | values[] (output units), `p` | `rm_gum_mc_summary` |
| `GUM.OUTPUT_CORRELATION` | output covariance[] (output-unit products), `m` | `rm_gum_output_correlation` |
| `GUM.UNCERTAINTY_CONTRIBUTIONS` | `c[], u[]` | `rm_gum_uncertainty_contributions` |
| `GUM.CONTRIBUTION_SHARES` | `c[], u[]` | `rm_gum_contribution_shares` |
| `GUM.SENSITIVITY_COEFFICIENTS` | model id, `x[]` | `rm_gum_sensitivity_coefficients` |
| `GUM.MIXED_DERIVATIVES` | model id, `x[]`, zero-based `i, j` | `rm_gum_mixed_derivatives` |
| `GUM.SECOND_ORDER_STANDARD_UNCERTAINTY` | model id, `x[], u[]` | `rm_gum_second_order_standard_uncertainty` |
| `GUM.GUM_VALIDATION` | `y, u, low, high, u_mc` (output units), significant digits (integer) | `rm_gum_gum_validation` |
| `GUM.MC_MULTIVARIATE_SUMMARY` | values[] (trial-major output units), `m` | `rm_gum_mc_multivariate_summary` |
| `GUM.MC_COVERAGE_REGION_FACTOR` | values[] (trial-major output units), `m`, estimates[] (output units), covariance[] (output-unit products), `p` | `rm_gum_mc_coverage_region_factor` |
| `GUM.UNCERTAINTY_BUDGET` | model id, `x[], u[], nu[], r[], p` | `rm_gum_uncertainty_budget` |
| `GUM.SAMPLE` | distribution[] (`kind,a,b,c`), raw seed bits (unitless double) | `rm_gum_sample` |
| `GUM.MONTE_CARLO_FIXED` | model id, distributions[] (rows of `kind,a,b,c`), raw seed bits, `p`, integer trials | `rm_gum_monte_carlo_fixed` |
| `GUM.MONTE_CARLO_ADAPTIVE` | model id, distributions[], raw seed bits, `p`, integer capacity, significant digits (1..15) | `rm_gum_monte_carlo_adaptive` |
| `GUM.MONTE_CARLO_FIXED_CORRELATED` | model id, mean[] (input units), `v[]`, raw seed bits, `p`, integer trials | `rm_gum_monte_carlo_fixed_correlated` |
| `GUM.TYPE_A_COVARIANCE_OF_MEANS` | paired `x[], y[]` (input units) | `rm_gum_type_a_covariance_of_means` |
| `GUM.TYPE_A_CORRELATION` | paired `x[], y[]` (input units) | `rm_gum_type_a_correlation` |
| `GUM.EFFECTIVE_DEGREES_OF_FREEDOM` | `c[], u[], nu[]` | `rm_gum_effective_degrees_of_freedom` |
| `GUM.RELATIVE_UNCERTAINTY_POWER_MODEL` | powers[] (unitless), `x[], u[]` | `rm_gum_relative_uncertainty_power_model` |
| `GUM.CONFORMITY_PROBABILITY` | `y, u, nu, lower, upper` | `rm_gum_conformity_probability` |
| `GUM.NONCONFORMANCE_PROBABILITY` | `y, u, nu, lower, upper` | `rm_gum_nonconformance_probability` |
| `GUM.ACCEPTANCE_LIMITS` | `lower, upper, u, min_probability`; returns lower and upper | `rm_gum_acceptance_limits` |
| `GUM.GUARD_BAND_SIMPLE` | `expanded_uncertainty, multiplier` | `rm_gum_guard_band_simple` |
| `GUM.ACCEPTANCE_LIMITS_GUARDED` | `lower, upper, w`; returns lower and upper | `rm_gum_acceptance_limits_guarded` |
| `GUM.CONFORMITY_DECISION` | `y, u, lower, upper, rule, parameter`; returns decision (0 accept, 1 reject) and probability | `rm_gum_conformity_decision` |
| `GUM.MEASUREMENT_CAPABILITY_INDEX` | `lower, upper, u` | `rm_gum_measurement_capability_index` |
| `GUM.TEST_UNCERTAINTY_RATIO` | `lower, upper, expanded_uncertainty` | `rm_gum_test_uncertainty_ratio` |
| `GUM.CONSUMER_RISK` | `y0, u0, lower, upper, a_lower, a_upper, u_m` | `rm_gum_consumer_risk` |
| `GUM.PRODUCER_RISK` | `y0, u0, lower, upper, a_lower, a_upper, u_m` | `rm_gum_producer_risk` |
| `GUM.EN_NUMBER` | `x, expanded_u_x, x_ref, expanded_u_ref` | `rm_gum_en_number` |
| `GUM.ZETA_SCORE` | `x, u_x, x_ref, u_ref` | `rm_gum_zeta_score` |
| `GUM.Z_SCORE` | `x, assigned, sigma_pt` | `rm_gum_z_score` |
| `GUM.Z_PRIME_SCORE` | `x, assigned, sigma_pt, u_assigned` | `rm_gum_z_prime_score` |
| `GUM.SCORE_CLASS` | `score, kind` (0 En, 1 zeta, 2 z, 3 z prime); returns 0, 1 or 2 | `rm_gum_score_class` |
| `GUM.DEGREE_OF_EQUIVALENCE` | `x, u_x, x_ref, u_ref, covariance`; returns d, u_d, 2 u_d | `rm_gum_degree_of_equivalence` |
| `GUM.PAIRWISE_DEGREE_OF_EQUIVALENCE` | `x_i, u_i, x_j, u_j`; returns d, u_d, 2 u_d | `rm_gum_pairwise_degree_of_equivalence` |
| `GUM.DEGREE_OF_EQUIVALENCE_TO_WEIGHTED_MEAN` | `i` (zero-based), `values[], uncertainties[]`; returns d, u_d, 2 u_d | `rm_gum_degree_of_equivalence_to_weighted_mean` |
| `GUM.CONSISTENCY_CHI_SQUARE` | `values[], uncertainties[]`; returns chi square, degrees of freedom, p | `rm_gum_consistency_chi_square` |
| `GUM.CONSENSUS_DERSIMONIAN_LAIRD` | `values[], uncertainties[]`; returns mean, uncertainty, tau squared | `rm_gum_consensus_dersimonian_laird` |
| `GUM.CONSENSUS_MANDEL_PAULE` | `values[], uncertainties[]`; returns mean, uncertainty, tau squared | `rm_gum_consensus_mandel_paule` |

Model enum numbers are **0 sum**, **1 product**, **2 sum of squares**.
Derivatives use the corresponding output units divided by the differentiated
input units (including repeated powers). Models are built in, not worksheet
callbacks. Distribution enum numbers and parameters are:

| kind | Distribution | a | b | c |
|---|---|---|---|---|
| 0 | Normal | mean (input units) | standard deviation (input units) | ignored |
| 1 | Rectangular | lower bound (input units) | upper bound (input units) | ignored |
| 2 | Triangular | lower bound (input units) | mode (input units) | upper bound (input units) |
| 3 | Arcsine | lower bound (input units) | upper bound (input units) | ignored |
| 4 | Student t | mean (input units) | scale (input units) | degrees of freedom (unitless) |

Raw word and seed arguments reinterpret the IEEE-754 bits of the supplied double
as a `uint64_t`; they do not convert the numeric value to an integer and do not
accept decimal seed strings. `0` supplies all-zero bits. Sampling uses SplitMix64
with state local to each call. Fixed and adaptive Monte Carlo distributions are
independent; the correlated variant takes a mean vector and covariance matrix.

Record results:

- Type A: mean, standard deviation, standard uncertainty, degrees of freedom.
- MC summary: mean, standard uncertainty, symmetric low, symmetric high,
  shortest low, shortest high. All have output units.
- Adaptive MC: the six summary fields, trials, batches, numerical tolerance.
- Sensitivities: model value, then sensitivity coefficients.
- Mixed derivatives: value, d_i, d_j, d_ii, d_ij, d_jj, d_iii, d_iij, d_ijj, d_jjj.
- Contributions: combined standard uncertainty, then variance contributions
  (squared output units); shares returns combined standard uncertainty, then
  unitless shares.
- Multivariate summary: estimates, then row-major covariance entries.
- Budget: model value, combined standard uncertainty, effective degrees of
  freedom, coverage factor, expanded uncertainty, then sensitivities. An empty
  correlation range selects independent inputs; finite input degrees of freedom
  require independence.
- GUM validation: d_low, d_high, delta (output units), passed (0 or 1).

See [C library](c-api.md), [core specifications](../spec/) and
[module documentation](../src/) for full input domains and result definitions.

## Errors

Invalid input and no valid numerical result map to `#NUM!` (Excel error 36).
This includes invalid probabilities, incompatible ranges and failed numeric
coercion. Other failures, including iteration limits and internal failures,
map to `#VALUE!` (Excel error 15). The XLL returns Excel errors rather than C
status records. Non-numeric cells in a range are rejected; use numeric ranges.

## Build

Run from the repository root. Install mingw-w64 (`x86_64-w64-mingw32-gcc`), the
Rust `x86_64-pc-windows-gnu` target, and Wine for the complete XLL checks.
The project gate is:

```sh
nice -n 10 bash tools/gate.sh
```

The XLL gate steps build the C static library and link the add-in and harness:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-gum-capi
cargo rustc --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-gum-capi --lib --crate-type staticlib -- --print native-static-libs
```

The gate obtains native link libraries from the second command. With
`XLL_FLAGS` as listed below and `NATIVE` as that library list, it runs:

```sh
x86_64-w64-mingw32-gcc $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c target/x86_64-pc-windows-gnu/release/libricemath_gum_capi.a $NATIVE -o target/xll/ricemath_gum.xll
x86_64-w64-mingw32-gcc $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c target/x86_64-pc-windows-gnu/release/libricemath_gum_capi.a $NATIVE -o target/xll/harness.exe
```

The output is `target/xll/ricemath_gum.xll`. The GCC runtime is linked inside the
binaries. No Microsoft SDK or signing certificate is needed. Missing optional
tools produce explicit skipped steps; a complete XLL validation needs all the
prerequisites above. A successful gate ends with `GATE GREEN`.

## Install and unblock (owner steps)

These are manual owner steps on the Windows desktop:

1. Obtain the built `ricemath_gum.xll` and copy it to a trusted folder you control.
2. Before adding a downloaded file, right-click that XLL, select **Properties**,
   tick **Unblock** on the General tab, then select **Apply** and **OK**. If there
   is no Unblock box, Windows has not marked that copy as downloaded.
3. In 64-bit Excel for Windows, select **File > Options > Add-ins**. Set Manage
   to **Excel Add-ins**, select **Go**, then **Browse**, and select the copied XLL.
   Enable its checkbox. Load only this add-in or the Office.js route, not both.
4. Enter `=GUM.NORMAL_CDF(1)` in a cell to check that the add-in loads.

The add-in is never signed (D55). Windows SmartScreen or Excel may warn about
an unsigned add-in. Unblock removes the downloaded-file mark; it does not sign
the file or override organization policy. If policy blocks unsigned add-ins,
ask the owner or administrator to resolve that policy before installation.
Do not disable security controls globally.

## The declarations

`excel-xll/src/xll_abi.h` contains this project’s own small declarations of the
64-bit Excel C ABI: operand layout, constants and callback signature. They
express the public interface; they are not copied Microsoft SDK code. No
Microsoft SDK file is in the tree or fetched by the build. The declarations
are covered by this repository’s **MIT OR Apache-2.0** licence, like the XLL.
No separate SDK licence or SDK redistribution is required for these own
declarations.

Compile-time size checks pin a UTF-16 code unit to 2 bytes, the operand type tag
to offset 24 and `XLOPER12` to 32 bytes. The unused union space preserves the
64-bit ABI layout. These checks prevent an incompatible layout from compiling;
the Wine harness exercises registration and callbacks without Excel. It does
not substitute for an owner load check in real Excel. No new source citation
or claim of having read a Microsoft reference is made here.

## Example

Enter these four formulas in separate worksheet cells. The harness calls their
exported UDFs and prints numeric results with 12 significant digits (`%.12g`),
followed by one invalid-probability result. Normal, Type B and coverage modules
are represented. This block is checked by the harness:

<!-- expected output of the XLL harness example -->
```text
GUM.NORMAL_CDF(1) = 0.841344746069
GUM.TYPE_B_RECTANGULAR(2) = 1.15470053838
GUM.EXPANDED_UNCERTAINTY(0.2,0.95,10) = 0.445627770397
GUM.NORMAL_QUANTILE(0) = #NUM!
```

## Conformity and comparison
The Excel XLL has the 21 conformity and comparison functions. Each one has a UDF in the table above.
A function that returns a record (for example `GUM.ACCEPTANCE_LIMITS`) gives one row of numbers. `GUM.CONFORMITY_DECISION` returns the decision and the probability. `GUM.SCORE_CLASS` returns the class as a number.
An invalid input gives `#NUM!`, as for the other UDFs. A limit that is absent is not available in Excel: give a number or use the C library.
The harness replays `tests/data/comparison.tsv` and `tests/data/conformity.tsv` (read in place) through the UDFs, with one invalid row for each function.
The coverage test reads `capi/include/ricemath_gum.h` and fails when a function has no UDF. It has no exception list.

## Technical notes

### Lint and tests

The gate uses these GCC flags, with every warning treated as an error:

```sh
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Werror -Icapi/include -Iexcel-xll/src"
```

It runs clang-tidy with `excel-xll/.clang-tidy`, target
`x86_64-w64-mingw32` and the mingw system include directory. It runs cppcheck
with `--platform=win64 --enable=warning,style,performance,portability
--error-exitcode=1 --inline-suppr --std=c11`. Exceptions must be local and
justified: `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>`. Do not weaken the gate flags.

The harness loads the actual XLL exports, checks every registration and all
numbered C functions, and replays generated fixture values and errors. Its
fixture-results file comes from the existing wasm example:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-gum-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_gum.xll target/xll/fixture_results.tsv tests/fixtures
```

The Wine prefix stays in `target/xll/wine`. The DLL overrides disable Wine’s
optional CLR and HTML components; they do not replace the XLL. Run from the
repository root so the harness finds `docs/excel-xll.md`.

`excel-xll/tests/docs.inc` is included in the harness translation unit. Given the
guide and loaded exports, it checks one function table entry per registered
Excel id and compares the marked example block line by line. Given a changed
example line, it fails and prints the first difference. Given a missing guide,
it fails with the path. The guide itself is the expected output, not a second
hand-maintained numerical fixture.
