# WebAssembly module and JavaScript wrapper

The unpublished `ricemath-gum-wasm` workspace member exposes the Rust core through
a plain C ABI. It uses no wasm-bindgen and requires no WebAssembly imports.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Crate, numbered ABI, 22 calls, ABI reference | done |
| 2 | Remaining numbered calls | done |
| 3 | JavaScript wrapper | done |
| 4 | Gate integration, types check, fixture replay | done |
| 5 | Wrapper documentation and example | done |

## Install from npm

```sh
npm install @ricemath/gum
```

Use Node 22 or later. The npm page is https://www.npmjs.com/package/@ricemath/gum.
The package ships the `.wasm` file; `load()` with no argument loads it.

## Build from source

Build from the repository root with the target installed:

```sh
cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-gum-wasm
```

The module is `target/wasm32-unknown-unknown/release/ricemath_gum_wasm.wasm`.
`WebAssembly.Module.imports(module)` returns `[]`.

## Build

Installing the target is an owner step: `rustup target add wasm32-unknown-unknown`.
Then build from the repository root:

```sh
cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-gum-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_gum_wasm.wasm`.

## Use from Node

Read the `.wasm` file, pass the bytes to `load` from `wasm/js/gum.js`, and call
members of `f64` or `f32`. See [JavaScript wrapper](#javascript-wrapper) for the
member table and [Example](#example) for a complete program.

## Rules

- Use one module instance per thread. An instance has one linear memory and one result area.
- The module has no imports: `WebAssembly.Module.imports(module)` returns `[]`.
- `f32` members round each float argument to f32 and widen the result to f64.
- A list has at most 16,777,216 values; larger lists give status 100.
- A panic in the module is a `WebAssembly.RuntimeError`, not a `GumError`.
- The npm package `@ricemath/gum` is published on npmjs.com.

## Module ABI

The module exports its linear `memory`. Addresses are unsigned 32-bit byte
offsets in that memory. Lists contain little-endian f64 slots in both variants;
`rm_gum_wasm_call_f32` rounds each float argument to f32 and widens each result
back to f64. Integer arguments retain their integer meaning in both variants.

| Export | Arguments | Result |
|---|---|---|
| `rm_gum_wasm_args` | `count: u32` | Argument list address, or 0 above the limit |
| `rm_gum_wasm_call` | `function: u32` | `status: i32`, f64 arithmetic |
| `rm_gum_wasm_call_f32` | `function: u32` | `status: i32`, f32 arithmetic |
| `rm_gum_wasm_result_ptr` | none | Last result list address |
| `rm_gum_wasm_result_len` | none | Last result list length in slots |
| `rm_gum_wasm_error_ptr` | none | Last error detail record address |
| `rm_gum_wasm_function_count` | none | 43 |
| `rm_gum_wasm_function_name` | `function: u32` | NUL-terminated name address, or 0 |
| `rm_gum_wasm_status_name` | `status: i32` | NUL-terminated status name address |
| `rm_gum_wasm_version` | none | NUL-terminated version address |

Call order: request the argument list with `rm_gum_wasm_args`, write its slots,
call the chosen arithmetic variant, check status, then read the result pointer
and length or the error record. The next argument allocation can invalidate the
argument pointer; the next call replaces the result and error details. Recreate
JavaScript views after calls that can grow memory. Copy results before another
call. Strings are module-owned and must not be modified.

The list limit is 16,777,216 values. An integer count or index is a nonnegative
whole number within that limit. A `bits` or `seed` slot carries the exact u64 bit
pattern, not its numerical conversion to f64; JavaScript can write it with
`DataView.setBigUint64(offset, value, true)`. Preserve these bits even when the
corresponding floating-point value would be a NaN.

Status 0 means success. Status 100 means `bad_call`: unknown number,
wrong scalar argument count, invalid integer, unknown model, or oversized list.
Errors leave the result list empty. Core errors use the C library's status
encoding: kind plus `256 * (position + 1)` when a position is known. Positions
refer to the named core argument list, including work and output buffers,
rather than flattened slot offsets. Kinds are 1 `invalid_input`, 2 `no_value`,
3 `no_convergence`, 4 `null_pointer`, 5 `panic`, and 6 `unknown_error`.
See [C status and detail semantics](c-api.md#status-and-error-details).

The shared `RmGumErrorDetail` record occupies 208 bytes. `code` repeats status;
`set` marks valid numeric fields. `field` and `reason` are NUL-terminated UTF-8.

| Field | Type | Byte offset |
|---|---|---|
| `code` | i32 | 0 |
| `set` | u32 | 4 |
| `expected` | u64 | 8 |
| `found` | u64 | 16 |
| `index` | u64 | 24 |
| `expected_value` | f64 | 32 |
| `found_value` | f64 | 40 |
| `field` | byte[32] | 48 |
| `reason` | byte[128] | 80 |

In the table, `a[]` consumes all remaining slots; `n, a[n]` gives a length prefix
where another list follows. Matrices are row-major. Output buffers and derivative
work buffers are allocated by the module. Models are built in: 0 sums inputs,
1 multiplies inputs, and 2 sums their squares. There are no host callbacks.
For sampling, `kind, a, b, c` uses the
[C distribution layout](c-api.md#distributions-and-callbacks); `seed` initializes
SplitMix64 for that call.

Numbers 0–16 follow the C export declaration order. The remaining numbers append
core functions. All 43 numbered calls are implemented.

| Number | Function | Argument slots | Result slots |
|---|---|---|---|
| 0 | `normal_cdf` | `z` | probability |
| 1 | `normal_quantile` | `p` | quantile |
| 2 | `student_t_cdf` | `t, nu` | probability |
| 3 | `student_t_quantile` | `p, nu` | quantile |
| 4 | `coverage_factor` | `p, nu` | factor |
| 5 | `expanded_uncertainty` | `u_c, p, nu` | expanded uncertainty |
| 6 | `coverage_probability` | `k, nu` | probability |
| 7 | `type_b_degrees_of_freedom` | `relative_uncertainty` | degrees of freedom |
| 8 | `combined_standard_uncertainty` | `n, c[n], u[]` | standard uncertainty |
| 9 | `combined_standard_uncertainty_correlated` | `n, c[n], q, u[q], r[]` | standard uncertainty |
| 10 | `combined_standard_uncertainty_covariance` | `n, c[n], v[]` | standard uncertainty |
| 11 | `effective_degrees_of_freedom` | `n, c[n], q, u[q], nu[]` | degrees of freedom |
| 12 | `uniform_open` | `bits` | uniform value |
| 13 | `mc_summary` | `p, values[]` | MC summary |
| 14 | `sample` | `kind, a, b, c, seed` | sample |
| 15 | `monte_carlo_fixed` | `model, p, seed, trials, n, distributions[4*n]` | MC summary |
| 16 | `monte_carlo_adaptive` | `model, p, seed, capacity, significant_digits, n, distributions[4*n]` | MC summary, trials, batches, numerical_tolerance |
| 17 | `uncertainty_budget` | `model, p, n, x[n], q, u[q], s, nu[s], r[]` | y, combined_standard_uncertainty, effective_degrees_of_freedom, coverage_factor, expanded_uncertainty, c[] |
| 18 | `sensitivity_coefficients` | `model, x[]` | `value, c[]` |
| 19 | `mixed_derivatives` | `model, i, j, x[]` | `value, d_i, d_j, d_ii, d_ij, d_jj` |
| 20 | `second_order_standard_uncertainty` | `model, n, x[n], u[]` | standard uncertainty |
| 21 | `uncertainty_contributions` | `n, c[n], u[]` | combined uncertainty, contributions[] |
| 22 | `contribution_shares` | `n, c[n], u[]` | combined uncertainty, shares[] |
| 23 | `relative_uncertainty_power_model` | `n, p[n], q, x[q], u[]` | relative uncertainty |
| 24 | `output_covariance` | `m, n, c[n], v[]` | output covariance matrix |
| 25 | `output_correlation` | `m, u_y[]` | output correlation matrix |
| 26 | `coverage_factor_trapezoidal` | `p, beta` | factor |
| 27 | `coverage_probability_trapezoidal` | `k, beta` | probability |
| 28 | `coverage_factor_arcsine` | `p` | factor |
| 29 | `coverage_region_probability` | `k, m` | probability |
| 30 | `coverage_region_factor` | `p, m` | factor |
| 31 | `monte_carlo_fixed_correlated` | `model, p, seed, trials, n, mean[n], v[]` | MC summary |
| 32 | `type_a_evaluation` | `values[]` | mean, standard_deviation, standard_uncertainty, degrees_of_freedom |
| 33 | `type_a_covariance_of_means` | `n, x[n], y[]` | covariance of means |
| 34 | `type_a_correlation` | `n, x[n], y[]` | correlation |
| 35 | `gum_validation` | `y, u_expanded, low, high, u_mc, significant_digits` | d_low, d_high, delta, passed (0 or 1) |
| 36 | `mc_multivariate_summary` | `m, values[]` | estimate[m], covariance[m*m] |
| 37 | `mc_coverage_region_factor` | `m, p, n, estimate[n], q, covariance[q], values[]` | coverage factor |
| 38 | `type_b_rectangular` | `half_width` | standard uncertainty |
| 39 | `type_b_triangular` | `half_width` | standard uncertainty |
| 40 | `type_b_arcsine` | `half_width` | standard uncertainty |
| 41 | `type_b_trapezoidal` | `half_width, beta` | standard uncertainty |
| 42 | `type_b_curvilinear_trapezoidal` | `half_width, d` | standard uncertainty |

MC summary slots: `mean, standard_uncertainty, symmetric_low, symmetric_high, shortest_low,
shortest_high`. Distributions use `kind, a, b, c`; each call initializes SplitMix64 with `seed`.
`trials` or adaptive `capacity` sizes the internal values buffer. Empty budget `r[]` means
independent inputs; otherwise it is the full correlation matrix. Multivariate values contain
one row of `m` outputs per trial. Work and output buffers are allocated internally.

## JavaScript wrapper

`wasm/js/gum.js` is an ES module for Node 22 and browsers with no static imports.
Its exports are frozen `STATUS` (C status kinds and `BAD_CALL: 100`), `GumError`,
and async `load(source)`. Pass an `ArrayBuffer`, a typed array (including a slice),
a `DataView`, or a compiled `WebAssembly.Module`; that form does no I/O. Loading returns exactly `version`,
`exports` (the raw module exports), `functionNames`, `f64`, and `f32`.

`load()` with no argument loads `gum.wasm` next to `gum.js` (`new URL('gum.wasm', import.meta.url)`):
Node reads it with `node:fs/promises`, a browser fetches it. The npm package `@ricemath/gum`
(`npm install @ricemath/gum`) ships that file. `wasm/build-npm.sh` builds the module and stages it with
the licence files in `wasm/js/` (git-ignored); `node --test wasm/tests/package.mjs` packs, installs and
loads the package offline. `.github/workflows/npm.yml` publishes on a tag `npm-v*` with npm trusted
publishing (OIDC, no token secret).

```js
import { load, GumError } from './wasm/js/gum.js';
// bytes is supplied by the caller, for example a Uint8Array from a local file.
const m = await load(bytes);
console.log(m.f64.normalCdf(0)); // 0.5
console.log(m.f64.combinedStandardUncertainty([3, 4], [1, 1])); // 5
try { m.f64.normalQuantile(-1); }
catch (error) {
  if (error instanceof GumError) console.log(error.status, error.code, error.input);
  // 257 invalid_input p
}
```

The member table below maps JavaScript names to the ABI functions above. Arguments
follow the argument-slot table with counts omitted: pass arrays for lists; the wrapper
supplies length prefixes. Distributions are flat `kind, a, b, c` lists. Pass `bigint`
for `bits` and `seed` to retain all 64 bits, including NaN bit patterns.

| Member | Module function |
|---|---|
| `normalCdf` | `normal_cdf` |
| `normalQuantile` | `normal_quantile` |
| `studentTCdf` | `student_t_cdf` |
| `studentTQuantile` | `student_t_quantile` |
| `coverageFactor` | `coverage_factor` |
| `expandedUncertainty` | `expanded_uncertainty` |
| `coverageProbability` | `coverage_probability` |
| `typeBDegreesOfFreedom` | `type_b_degrees_of_freedom` |
| `combinedStandardUncertainty` | `combined_standard_uncertainty` |
| `combinedStandardUncertaintyCorrelated` | `combined_standard_uncertainty_correlated` |
| `combinedStandardUncertaintyCovariance` | `combined_standard_uncertainty_covariance` |
| `effectiveDegreesOfFreedom` | `effective_degrees_of_freedom` |
| `uniformOpen` | `uniform_open` |
| `mcSummary` | `mc_summary` |
| `sample` | `sample` |
| `monteCarloFixed` | `monte_carlo_fixed` |
| `monteCarloAdaptive` | `monte_carlo_adaptive` |
| `uncertaintyBudget` | `uncertainty_budget` |
| `sensitivityCoefficients` | `sensitivity_coefficients` |
| `mixedDerivatives` | `mixed_derivatives` |
| `secondOrderStandardUncertainty` | `second_order_standard_uncertainty` |
| `uncertaintyContributions` | `uncertainty_contributions` |
| `contributionShares` | `contribution_shares` |
| `relativeUncertaintyPowerModel` | `relative_uncertainty_power_model` |
| `outputCovariance` | `output_covariance` |
| `outputCorrelation` | `output_correlation` |
| `coverageFactorTrapezoidal` | `coverage_factor_trapezoidal` |
| `coverageProbabilityTrapezoidal` | `coverage_probability_trapezoidal` |
| `coverageFactorArcsine` | `coverage_factor_arcsine` |
| `coverageRegionProbability` | `coverage_region_probability` |
| `coverageRegionFactor` | `coverage_region_factor` |
| `monteCarloFixedCorrelated` | `monte_carlo_fixed_correlated` |
| `typeAEvaluation` | `type_a_evaluation` |
| `typeACovarianceOfMeans` | `type_a_covariance_of_means` |
| `typeACorrelation` | `type_a_correlation` |
| `gumValidation` | `gum_validation` |
| `mcMultivariateSummary` | `mc_multivariate_summary` |
| `mcCoverageRegionFactor` | `mc_coverage_region_factor` |
| `typeBRectangular` | `type_b_rectangular` |
| `typeBTriangular` | `type_b_triangular` |
| `typeBArcsine` | `type_b_arcsine` |
| `typeBTrapezoidal` | `type_b_trapezoidal` |
| `typeBCurvilinearTrapezoidal` | `type_b_curvilinear_trapezoidal` |

Both precision objects also expose `call(name, args)`, which accepts the exact flat ABI
slots (including counts) and returns a frozen array of result slots. Function numbers
are looked up in `functionNames`; an unknown name throws status 100 before any module
call. Named methods return numbers, frozen arrays, or frozen result objects with Rust
field names. Adaptive Monte Carlo returns `{ summary, trials, batches,
numerical_tolerance }`; budget results include `c`. The derivative object contains the
six fields exposed by this ABI. No numerical formulas run in JavaScript.

Every memory view is made after the relevant export calls. Results are copied before
return, so later calls and memory growth do not invalidate them. `GumError` extends
`Error` and carries `status` (the complete encoded C status), `code` (the status kind
name, such as `invalid_input`), `input` (the detail field), and `reason`.
`gum.d.ts` declares all members and exports result types without a runtime import.
The package is private and has no dependencies or scripts.

After building, run this Node one-liner from the repository root to check two members:

```sh
node --input-type=module -e "import {readFileSync} from 'node:fs'; import {load} from './wasm/js/gum.js'; const m = await load(readFileSync('target/wasm32-unknown-unknown/release/ricemath_gum_wasm.wasm')); console.log(m.f64.normalCdf(0), m.f64.combinedStandardUncertainty([3,4], [1,1]));"
```

Expected output: `0.5 5`. Error and declaration-parity checks can be run with the
Node's built-in assertions (run the block with `node --input-type=module`):

```js
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, GumError, STATUS } from './wasm/js/gum.js';
const bytes = readFileSync('target/wasm32-unknown-unknown/release/ricemath_gum_wasm.wasm');
const m = await load(bytes);
for (const f of [m.f64, m.f32]) {
  assert.throws(() => f.normalQuantile(-1), e => e instanceof GumError
    && e.status === 257 && e.code === 'invalid_input' && e.input === 'p'
    && e.reason.length > 0);
  assert.throws(() => f.call('unknown', []), e => e instanceof GumError
    && e.status === STATUS.BAD_CALL);
  const summary = f.mcSummary(0.5, [1, 2, 3, 4, 5]);
  assert(Object.isFrozen(summary));
  assert.equal(summary.mean, 3);
}
const declarations = readFileSync('wasm/js/gum.d.ts', 'utf8').split('export interface Functions {')[1].split('}')[0];
const names = [...declarations.matchAll(/^  (\w+)\(/gm)].map(match => match[1]);
assert.deepEqual(names.sort(), Object.keys(m.f64).sort());
assert.deepEqual(Object.keys(m.f32).sort(), Object.keys(m.f64).sort());
const summary = m.f64.mcSummary(0.5, [1, 2, 3, 4, 5]);
m.exports.memory.grow(1);
assert.equal(m.f64.normalCdf(0), 0.5);
assert.equal(summary.mean, 3);
for (const source of [bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength),
  new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength), await WebAssembly.compile(bytes)]) {
  assert.equal((await load(source)).f64.normalCdf(0), 0.5);
}
assert.equal(m.f64.uniformOpen(0xffffffffffffffffn),
  m.f64.call('uniform_open', [0xffffffffffffffffn])[0]);
console.log('wrapper values, errors, declarations, input forms and memory growth: passed');
```

## Conformity and comparison

The module and the JavaScript wrapper have all the functions of the conformity and comparison notes: `conformityProbability`, `conformityDecision`, `enNumber`, `consensusDersimonianLaird`, `consensusMandelPaule` and the others of the notes, with the same names in camel case.
A result with several values is a frozen object, for example `{ mean, standard_uncertainty, tau_squared }`. An absent limit is `null`. An error is a thrown `GumError`; an error never crosses the module call.
Plain call: En number of the value 1 with expanded uncertainty 2 and the reference 0 with expanded uncertainty 2 is 0.35355339. The tests replay the common reference files and check one invalid input (a negative uncertainty gives `invalid_input` with the argument name).

## Tests and proof of equal bits

The gate builds the module when Node and `wasm32-unknown-unknown` are installed,
then runs `wasm/tests/check-types.mjs` and `wasm/tests/replay.mjs`. Missing Node or
the target prints `SKIPPED:`. Neither check needs a package install.

The declaration check compares JavaScript value exports with their declarations,
checks every `Functions` member against both precision objects, and checks that
the package is private with no dependencies.

`wasm/examples/fixture_results.rs` includes all twenty fixture tables directly.
It checks each expressible call against the fixture error column and writes tab-separated
`R` records: precision, function number, case, argument bits, result bits, status,
and detail field (`-` for empty). Bits are sixteen hexadecimal digits, including
f32 results widened exactly to f64; random words retain their raw u64 slots.
The last line is `END <count>`. Node checks the import list is empty, replays these
records through `call`, compares every bit (including NaNs), status and field,
checks counts and function coverage, then compares three named members with `call`.
At most twenty numerical differences are printed before failure.

The replay checks 3,833 calls: 3,737 fixture cases and 96 region calls bundled
with multivariate summary cases. The producer asserts 1,046 native-only cases: `model_value`,
`splitmix64`, models absent from `Builtin`, and explicit short output/work buffers.
All budget fixtures use unsupported models, so function 17 is explicitly excluded
from fixture-backed function coverage. The ABI and fixtures are unchanged.

Run the checks from the repository root after the gate has built the module:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-gum-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/check-types.mjs
node wasm/tests/replay.mjs
```

## Example

[wasm/js/example.mjs](../wasm/js/example.mjs) calls five members from different
modules and reports an invalid probability with its status and error details.
Run it from the repository root after building the module:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_gum_wasm.wasm
```

The gate runs this program and compares its output with the following block.
Every result and error detail below comes from the module.

<!-- expected output of wasm/js/example.mjs -->
```text
version 0.1.2
normalCdf(0) = 0.5
studentTQuantile(0.975, 10) = 2.228138851986275
combinedStandardUncertainty([3, 4], [1, 1]) = 5
typeBRectangular(1) = 0.5773502691896258
typeAEvaluation([1, 2, 3, 4, 5]) = {"mean":3,"standard_deviation":1.5811388300841898,"standard_uncertainty":0.7071067811865476,"degrees_of_freedom":4}
error: status 257, code invalid_input, input p, reason must be finite and strictly between 0 and 1
```
