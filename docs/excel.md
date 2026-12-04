# Excel Office.js add-in

## Status

The add-in is implemented and nothing is published to AppSource or npm. The
native XLL chain follows this Office.js chain; this document covers Office.js.
See [WebAssembly](wasm.md) for the underlying module and JavaScript wrapper.

## Functions

The namespace is `GUM`: enter `=GUM.NORMAL_CDF(1)` in a worksheet cell.
All calculations use double precision (`f64`) only. The add-in does not expose
`f32`. Quantities are unit-neutral; use consistent units for each input.
Sensitivities have output units per input unit, covariances have the product of
the two quantity units, and probabilities, factors and degrees of freedom are
unitless. The arguments below are in worksheet order.

A range is flattened row by row. Paired ranges must have matching lengths;
an n by n matrix must contain n squared entries. Model IDs are 0 (sum),
1 (product), and 2 (sum of squares). Indices are zero-based. Pass random bits and
seeds as quoted decimal text to preserve all 64 bits. Formulas here use commas;
Excel's argument and array separators depend on the worksheet locale.

Some mathematical interfaces permit positive infinity, but Excel has no numeric
infinity literal. Supply finite positive degrees of freedom in worksheet formulas;
for normal coverage use `NORMAL_QUANTILE((1+p)/2)` directly. An infinite result
cannot be represented as an ordinary Excel number.

The table includes every ID in `excel/generated/functions.json`. Rust function
names refer to their definitions under `src/`; the wasm wrapper supplies built-in
models, buffers and the seeded random source.

| Excel name | Arguments: units and ranges | Rust function | Result / spill layout |
|---|---|---|---|
| `GUM.COMBINED_STANDARD_UNCERTAINTY` | `c`: Nonempty finite sensitivities, output unit per input unit, row by row.; `u`: Finite standard uncertainties >= 0 in input units, same length as c. | `combined_standard_uncertainty` | Combined standard uncertainty in output units. |
| `GUM.COMBINED_STANDARD_UNCERTAINTY_CORRELATED` | `c`: Nonempty finite sensitivities, output unit per input unit, row by row.; `u`: Finite standard uncertainties >= 0 in input units, same length as c.; `r`: Unitless n by n symmetric correlations in [-1, 1], diagonal 1, row by row. | `combined_standard_uncertainty_correlated` | Combined standard uncertainty in output units. |
| `GUM.COMBINED_STANDARD_UNCERTAINTY_COVARIANCE` | `c`: Nonempty finite sensitivities, output unit per input unit, row by row.; `v`: Finite symmetric n by n covariances in input-unit products, diagonal >= 0, row by row. | `combined_standard_uncertainty_covariance` | Combined standard uncertainty in output units. |
| `GUM.OUTPUT_COVARIANCE` | `c`: Nonempty finite m by n sensitivities in output unit per input unit, row by row.; `m`: Unitless integer output count from 1 through 4294967295.; `v`: Finite symmetric n by n covariances in input-unit products, diagonal >= 0, row by row. | `output_covariance` | The m by m output covariances in output-unit products, row by row as a column. |
| `GUM.OUTPUT_CORRELATION` | `u_y`: Finite symmetric m by m covariances in output-unit products, positive diagonal.; `m`: Unitless integer output count in 1..4294967295. | `output_correlation` | Unitless correlations row by row as a column. |
| `GUM.SENSITIVITY_COEFFICIENTS` | `model`: Unitless model integer: 0 sum, 1 product, 2 sum of squares.; `x`: Nonempty finite input estimates in input units, row by row. | `sensitivity_coefficients` | One row: value in output units, then c in output unit per input unit. |
| `GUM.MIXED_DERIVATIVES` | `model`: Unitless model integer: 0 sum, 1 product, 2 sum of squares.; `x`: Nonempty finite input estimates in input units, row by row.; `i`: Unitless integer input index in 0..x.length-1.; `j`: Unitless integer input index in 0..x.length-1; may equal i. | `mixed_derivatives` | One row: value, d_i, d_j, d_ii, d_ij, d_jj; output units divided by differentiated input units. |
| `GUM.NORMAL_CDF` | `z`: Unitless normal variate, not NaN; infinities allowed. | `normal_cdf` | Unitless probability in [0, 1]. |
| `GUM.NORMAL_QUANTILE` | `p`: Finite unitless probability strictly between 0 and 1. | `normal_quantile` | Unitless normal variate. |
| `GUM.UNIFORM_OPEN` | `bits`: Unitless u64 digit text in 0..18446744073709551615. | `uniform_open` | Unitless value strictly between 0 and 1. |
| `GUM.SAMPLE` | `distribution`: Unitless integer: 0 normal, 1 rectangular, 2 triangular, 3 arcsine, 4 Student t.; `a`: Finite mean or lower bound in quantity units.; `b`: Finite standard deviation >= 0, upper bound > a, triangular mode in [a,c], or t scale > 0; quantity units.; `c`: Triangular upper bound > a in quantity units, or finite t degrees of freedom > 0; otherwise ignored.; `rng`: Unitless u64 seed digit text in 0..18446744073709551615. | `sample` | Sample in quantity units. |
| `GUM.SECOND_ORDER_STANDARD_UNCERTAINTY` | `model`: Unitless model integer: 0 sum, 1 product, 2 sum of squares.; `x`: Nonempty finite input estimates in input units, row by row.; `u`: Finite uncertainties >= 0 in input units, same length as x. | `second_order_standard_uncertainty` | Standard uncertainty in output units. |
| `GUM.STUDENT_T_CDF` | `t`: Unitless t variate, not NaN; infinities allowed.; `nu`: Finite unitless degrees of freedom > 0. | `student_t_cdf` | Unitless probability in [0, 1]. |
| `GUM.STUDENT_T_QUANTILE` | `p`: Finite unitless probability strictly between 0 and 1.; `nu`: Finite unitless degrees of freedom > 0. | `student_t_quantile` | Unitless t variate. |
| `GUM.COVERAGE_FACTOR_TRAPEZOIDAL` | `p`: Finite unitless probability strictly between 0 and 1.; `beta`: Finite unitless top-to-base ratio in [0, 1]. | `coverage_factor_trapezoidal` | Unitless coverage factor. |
| `GUM.COVERAGE_PROBABILITY_TRAPEZOIDAL` | `k`: Unitless nonnegative factor, not NaN; infinity allowed.; `beta`: Finite unitless top-to-base ratio in [0, 1]. | `coverage_probability_trapezoidal` | Unitless probability in [0, 1]. |
| `GUM.COVERAGE_FACTOR_ARCSINE` | `p`: Finite unitless probability strictly between 0 and 1. | `coverage_factor_arcsine` | Unitless coverage factor. |
| `GUM.COVERAGE_FACTOR` | `p`: Finite unitless probability strictly between 0 and 1.; `nu`: Unitless degrees of freedom > 0; positive infinity allowed. | `coverage_factor` | Unitless coverage factor. |
| `GUM.EXPANDED_UNCERTAINTY` | `u_c`: Finite combined standard uncertainty >= 0 in quantity units.; `p`: Finite unitless probability strictly between 0 and 1.; `nu`: Unitless degrees of freedom > 0; positive infinity allowed. | `expanded_uncertainty` | Expanded uncertainty in quantity units. |
| `GUM.COVERAGE_PROBABILITY` | `k`: Unitless nonnegative factor, not NaN; infinity allowed.; `nu`: Unitless degrees of freedom > 0; positive infinity allowed. | `coverage_probability` | Unitless probability in [0, 1]. |
| `GUM.COVERAGE_REGION_PROBABILITY` | `k`: Unitless nonnegative factor, not NaN; infinity allowed.; `m`: Unitless integer output count in 1..100. | `coverage_region_probability` | Unitless probability in [0, 1]. |
| `GUM.COVERAGE_REGION_FACTOR` | `p`: Finite unitless probability strictly between 0 and 1.; `m`: Unitless integer output count in 1..100. | `coverage_region_factor` | Unitless coverage factor. |
| `GUM.TYPE_A_EVALUATION` | `values`: 2..4294967295 finite observations in quantity units, row by row. | `type_a_evaluation` | One row: mean, standard_deviation, standard_uncertainty in quantity units, then unitless degrees_of_freedom. |
| `GUM.TYPE_A_COVARIANCE_OF_MEANS` | `x`: 2..4294967295 finite observations in x units, row by row.; `y`: Finite paired observations in y units, same length as x. | `type_a_covariance_of_means` | Covariance in the product of x and y units. |
| `GUM.TYPE_A_CORRELATION` | `x`: 2..4294967295 finite observations in x units with nonzero uncertainty.; `y`: Finite paired observations in y units with nonzero uncertainty, same length as x. | `type_a_correlation` | Unitless correlation in [-1, 1]. |
| `GUM.MC_SUMMARY` | `values`: At least two finite values in output units, row by row; enough for p.; `p`: Finite unitless probability strictly between 0 and 1. | `mc_summary` | One row: mean, standard_uncertainty, symmetric_low, symmetric_high, shortest_low, shortest_high in output units. |
| `GUM.GUM_VALIDATION` | `y`: Finite estimate in output units.; `u_expanded`: Finite expanded uncertainty >= 0 in output units.; `low`: Finite lower endpoint in output units.; `high`: Finite upper endpoint >= low in output units.; `u_mc`: Finite Monte Carlo standard uncertainty > 0 in output units.; `significant_digits`: Unitless integer in 1..6. | `gum_validation` | One row: d_low, d_high, delta in output units, then passed as TRUE/FALSE. |
| `GUM.MC_MULTIVARIATE_SUMMARY` | `values`: At least two finite trial rows of m outputs in output units, row by row.; `m`: Unitless integer output count in 1..16777216. | `mc_multivariate_summary` | One row: estimate in output units, then covariance in output-unit products, row by row. |
| `GUM.MC_COVERAGE_REGION_FACTOR` | `values`: Finite trial rows of m outputs in output units, row by row.; `m`: Unitless integer output count in 1..16777216.; `estimate`: m finite estimates in output units.; `covariance`: Finite symmetric positive definite m by m covariances in output-unit products.; `p`: Finite unitless probability strictly between 0 and 1. | `mc_coverage_region_factor` | Unitless coverage factor. |
| `GUM.MONTE_CARLO_FIXED` | `model`: Unitless model integer: 0 sum, 1 product, 2 sum of squares.; `inputs`: Nonempty rows [distribution, a, b, c]: 0 normal (mean, sd >= 0), 1 rectangular (low, high > low), 2 triangular (low, mode, high), 3 arcsine (low, high), 4 t (mean, scale > 0, nu > 0); finite quantity units except unitless nu.; `rng`: Unitless u64 seed digit text in 0..18446744073709551615.; `p`: Finite unitless probability strictly between 0 and 1.; `values`: Unitless integer trial count in 2..16777216; enough for p. | `monte_carlo_fixed` | One row: mean, standard_uncertainty, symmetric_low, symmetric_high, shortest_low, shortest_high in output units. |
| `GUM.MONTE_CARLO_FIXED_CORRELATED` | `model`: Unitless model integer: 0 sum, 1 product, 2 sum of squares.; `mean`: Nonempty finite input means in input units.; `v`: Finite symmetric positive semidefinite covariance in input-unit products, row by row.; `rng`: Unitless u64 seed digit text in 0..18446744073709551615.; `p`: Finite unitless probability strictly between 0 and 1.; `values`: Unitless integer trial count in 2..16777216; enough for p. | `monte_carlo_fixed_correlated` | One row: mean, standard_uncertainty, symmetric_low, symmetric_high, shortest_low, shortest_high in output units. |
| `GUM.MONTE_CARLO_ADAPTIVE` | `model`: Unitless model integer: 0 sum, 1 product, 2 sum of squares.; `inputs`: Nonempty rows [distribution, a, b, c]: 0 normal (mean, sd >= 0), 1 rectangular (low, high > low), 2 triangular (low, mode, high), 3 arcsine (low, high), 4 t (mean, scale > 0, nu > 0); finite quantity units except unitless nu.; `rng`: Unitless u64 seed digit text in 0..18446744073709551615.; `p`: Finite unitless probability strictly between 0 and 1.; `significant_digits`: Unitless integer in 1..15.; `values`: Unitless integer capacity in 2..16777216; at least two complete batches of >= 10000. | `monte_carlo_adaptive` | One row: mean, standard_uncertainty, symmetric_low, symmetric_high, shortest_low, shortest_high in output units. Then unitless trials, batches, and numerical_tolerance in output units. |
| `GUM.EFFECTIVE_DEGREES_OF_FREEDOM` | `c`: Nonempty finite sensitivities in output unit per input unit, row by row.; `u`: Finite standard uncertainties >= 0 in input units, same length as c.; `nu`: Unitless degrees of freedom > 0 or positive infinity, same length as c. | `effective_degrees_of_freedom` | Unitless effective degrees of freedom; positive infinity allowed. |
| `GUM.TYPE_B_DEGREES_OF_FREEDOM` | `relative_uncertainty`: Finite unitless relative uncertainty >= 0; zero gives positive infinity. | `type_b_degrees_of_freedom` | Unitless degrees of freedom. |
| `GUM.TYPE_B_RECTANGULAR` | `half_width`: Finite half-width >= 0 in quantity units. | `type_b_rectangular` | Standard uncertainty in quantity units. |
| `GUM.TYPE_B_TRIANGULAR` | `half_width`: Finite half-width >= 0 in quantity units. | `type_b_triangular` | Standard uncertainty in quantity units. |
| `GUM.TYPE_B_ARCSINE` | `half_width`: Finite half-width >= 0 in quantity units. | `type_b_arcsine` | Standard uncertainty in quantity units. |
| `GUM.TYPE_B_TRAPEZOIDAL` | `half_width`: Finite half-width >= 0 in quantity units.; `beta`: Finite unitless top-to-base ratio in [0, 1]. | `type_b_trapezoidal` | Standard uncertainty in quantity units. |
| `GUM.TYPE_B_CURVILINEAR_TRAPEZOIDAL` | `half_width`: Finite half-width >= 0 in quantity units.; `d`: Finite spread in quantity units in [0, half_width]. | `type_b_curvilinear_trapezoidal` | Standard uncertainty in quantity units. |
| `GUM.UNCERTAINTY_BUDGET` | `model`: Unitless model integer: 0 sum, 1 product, 2 sum of squares.; `x`: Nonempty finite estimates in input units.; `u`: Finite uncertainties >= 0 in input units, same length as x.; `nu`: Unitless degrees of freedom > 0 or positive infinity, same length as x.; `r`: Empty for independent inputs; otherwise symmetric n by n unitless correlations in [-1,1], diagonal 1, all nu infinite.; `p`: Finite unitless probability strictly between 0 and 1. | `uncertainty_budget` | One row: y, combined_standard_uncertainty in output units, unitless effective_degrees_of_freedom, coverage_factor, expanded_uncertainty in output units, then c in output unit per input unit. |
| `GUM.UNCERTAINTY_CONTRIBUTIONS` | `c`: Nonempty finite sensitivities in output unit per input unit, row by row.; `u`: Finite standard uncertainties >= 0 in input units, same length as c. | `uncertainty_contributions` | One row: combined_standard_uncertainty in output units, then contributions in output units. |
| `GUM.CONTRIBUTION_SHARES` | `c`: Nonempty finite sensitivities in output unit per input unit, row by row.; `u`: Finite standard uncertainties >= 0 in input units, same length as c. | `contribution_shares` | One row: combined_standard_uncertainty in output units, then shares as unitless variance fractions; zero total is invalid. |
| `GUM.RELATIVE_UNCERTAINTY_POWER_MODEL` | `p`: Nonempty finite unitless exponents.; `x`: Finite nonzero estimates in input units, same length as p.; `u`: Finite uncertainties >= 0 in input units, same length as p. | `relative_uncertainty_power_model` | Unitless relative standard uncertainty. |

Scalar results occupy one cell. Row results spill to the right. `OUTPUT_COVARIANCE`
and `OUTPUT_CORRELATION` return a column containing the matrix entries row by row.
Leave enough blank cells for spill results. The module limits lists to 16,777,216
values even where an argument's integer representation allows a larger count.
Monte Carlo input distribution rows always have four entries `[kind,a,b,c]`;
unused entries still occupy a slot. For triangular inputs use `a <= b <= c` with
`a < c`; for t inputs `c` is finite positive degrees of freedom.

## Errors

| Wrapper error | Excel cell | Hover message |
|---|---|---|
| `invalid_input`, `no_value` | `#NUM!` | Input name, when present, followed by the reason. |
| `no_convergence` | `#VALUE!` | Reason, such as an exhausted adaptive trial buffer. |
| Other `GumError` codes, including `bad_call` | `#VALUE!` | Input name, when present, followed by the reason. |

The shared runtime creates `CustomFunctions.Error` objects. Excel displays the
cell code and makes the message available on hover. For example an invalid
probability reports `p: must be finite and strictly between 0 and 1`.
`#N/A` is supported by the runtime error factory, but no current `GumError`
category maps to it. Exceptions other than `GumError` are rethrown, including
initialization failures and WebAssembly traps; they do not receive this mapping.

## How it works

`excel/src/functions.html` is the shared runtime page. It loads Office.js and
`register.js`; after `Office.onReady`, the registration module fetches the wasm
bytes, calls `setEngine`, installs the Excel error factory and associates all
43 IDs with their functions. The manifest selects namespace `GUM` and a
long-lived shared runtime.

`excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json`
from the function JSDoc. The checked-in metadata gives Excel its names, argument
help and result shapes. Use `functions-json --check` to check it without writing.
Do not edit the generated JSON by hand.

`excel/src/functions.ts` reshapes worksheet ranges and calls `wasm/js/gum.js`.
That wrapper invokes the Rust wasm ABI and decodes values and error details.
The Rust functions perform the mathematics through `libm`; Excel calls the same
`f64` implementation tested by the native fixture replay. No server calculation
or runtime npm dependency is needed. Office.js itself loads from the hosted URL
in the runtime page.

## Build and sideload

Owner steps (not run by the gate for sideloading or online validation):

1. Install the wasm target if needed: `rustup target add wasm32-unknown-unknown`.
   Install the host tools shown in the next section and add their `.bin` directory
   to `PATH`.
2. Build the wasm module from the repository root, then copy it to the location
   expected by the add-in builder:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-gum-wasm --target wasm32-unknown-unknown
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_gum_wasm.wasm target/wasm/
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Confirm `target/excel/dist/excel/src/ricemath_gum_wasm.wasm` exists. The builder
   reports `SKIPPED` if the module is absent; that output cannot calculate formulas.
   Serve **the `target/excel/dist` directory** over HTTPS on `localhost:3000`, with
   a locally trusted certificate and the correct wasm MIME type `application/wasm`.
4. The manifest URLs are placeholders for this local sideload setup. Check that
   `https://localhost:3000/excel/src/functions.html`,
   `https://localhost:3000/excel/src/register.js` and
   `https://localhost:3000/excel/generated/functions.json` resolve from Excel.
   Keep the built directory layout so the wrapper's relative imports resolve.
5. In an Excel host that supports custom functions and shared runtime, use
   **Insert > Add-ins > Upload My Add-in** and choose
   `target/excel/dist/excel/manifest.xml`. Enter `=GUM.NORMAL_CDF(1)` to check it.
   Upload availability depends on the host and the organization's add-in policy.
6. An online `office-addin-manifest validate target/excel/dist/excel/manifest.xml`
   is an owner check with that separate tool installed. It is not a gate step.
   The gate's local manifest check validates the repository's XML and resources;
   it does not certify host compatibility or publication readiness.

These steps do not publish the add-in. The gate only builds the distribution and
checks it locally; it neither serves HTTPS nor opens Excel.

## Lint and tests

Install host tools as an owner step, outside this repository:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select another host tool prefix. The add-in package is
private with no runtime dependencies. The gate never runs `npm install`.
An ESLint exception must be on the next line's scope and have this syntax:
`// eslint-disable-next-line <rule> -- <reason>`. No exception is needed here.

From the repository root, run `nice -n 10 tools/gate.sh`. Its Excel steps are:

- **Excel: functions.json matches the JSDoc**: `functions-json --check`.
- **Excel: tsc --strict --noEmit**: checks the runtime and test types, with Node
  types when installed. Erasable TypeScript syntax is required.
- **Excel: eslint (typescript-eslint strict) and prettier --check**: checks typed
  runtime and tests, exception comments and formatting throughout `excel/`.
- **Excel: manifest check**: `node excel/tools/addin.mjs check-manifest`.
- **Excel: custom functions under Node over the wasm module**: runs every
  `excel/tests/*.test.ts` using `node:test`, without Excel.
- **Excel: add-in build**: `node excel/tools/addin.mjs build target/excel/dist`.

Missing optional host tools print `SKIPPED`. Node and the installed wasm target
are needed for the Excel tests. After the gate builds the module and native
fixture results, run the focused checks with Node 22's type stripping:

```sh
RICEMATH_GUM_WASM="$PWD/target/wasm/ricemath_gum_wasm.wasm" RICEMATH_GUM_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
```

The replay compares native fixture results and Excel results bit for bit, including
error mappings. `excel/tests/docs.test.ts` checks every ID, the document sections,
the example source and its exact output. Its mutation check changes one output
line and verifies that the assertion names that line. No test needs an Excel host.
A successful gate ends with `GATE GREEN`.

## Example

[excel/examples/example.ts](../excel/examples/example.ts) loads the module named
by its first argument, sets the engine and prints five successful formulas from
different modules and two error cells. Values use 12 significant digits; Excel's
visible rounding depends on the cell format. The text after an error code is its
hover message. The adaptive example deliberately exhausts the trial buffer at
15 significant digits to show `#VALUE!`.

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_gum_wasm.wasm
```

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Cell value / hover message
=GUM.NORMAL_CDF(1) | 0.841344746069
=GUM.STUDENT_T_QUANTILE(0.975,10) | 2.22813885199
=GUM.COMBINED_STANDARD_UNCERTAINTY({3,4},{1,1}) | 5.00000000000
=GUM.TYPE_B_RECTANGULAR(1) | 0.577350269190
=GUM.COVERAGE_FACTOR(0.95,10) | 2.22813885199
=GUM.NORMAL_QUANTILE(-1) | #NUM!: p: must be finite and strictly between 0 and 1
=GUM.MONTE_CARLO_ADAPTIVE(0,{0,0,1,0},"1",0.95,15,20000) | #VALUE!: buffer cannot hold another complete batch
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/gum.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("Usage: example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

const cells: [string, () => number | number[][]][] = [
  ["=GUM.NORMAL_CDF(1)", (): number => f.normal_cdf(1)],
  ["=GUM.STUDENT_T_QUANTILE(0.975,10)", (): number => f.student_t_quantile(0.975, 10)],
  [
    "=GUM.COMBINED_STANDARD_UNCERTAINTY({3,4},{1,1})",
    (): number => f.combined_standard_uncertainty([[3, 4]], [[1, 1]]),
  ],
  ["=GUM.TYPE_B_RECTANGULAR(1)", (): number => f.type_b_rectangular(1)],
  ["=GUM.COVERAGE_FACTOR(0.95,10)", (): number => f.coverage_factor(0.95, 10)],
  ["=GUM.NORMAL_QUANTILE(-1)", (): number => f.normal_quantile(-1)],
  [
    '=GUM.MONTE_CARLO_ADAPTIVE(0,{0,0,1,0},"1",0.95,15,20000)',
    (): number[][] => f.monte_carlo_adaptive(0, [[0, 0, 1, 0]], "1", 0.95, 15, 20000),
  ],
];
console.log("Formula | Cell value / hover message");
for (const [formula, evaluate] of cells) {
  try {
    const value = evaluate();
    if (typeof value !== "number") throw new Error("Expected an error cell");
    console.log(`${formula} | ${value.toPrecision(12)}`);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}
```
