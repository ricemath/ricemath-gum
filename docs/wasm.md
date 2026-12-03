# WebAssembly module and JavaScript wrapper

The unpublished `ricemath-gum-wasm` workspace member exposes the Rust core through
a plain C ABI. It uses no wasm-bindgen and requires no WebAssembly imports.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Crate, numbered ABI, 22 calls, ABI reference | Implemented |
| 2 | Remaining numbered calls | Implemented |
| 3 | JavaScript wrapper | Pending |
| 4 | Gate integration, types check, fixture replay | Pending |
| 5 | Wrapper documentation and example | Pending |

Build from the repository root with the target installed:

```sh
cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-gum-wasm
```

The module is `target/wasm32-unknown-unknown/release/ricemath_gum_wasm.wasm`.
`WebAssembly.Module.imports(module)` returns `[]`.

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

An MC summary contains `mean, standard_uncertainty, symmetric_low, symmetric_high,
shortest_low, shortest_high`, in that order. Each input distribution occupies
`kind, a, b, c` slots, as for `sample`. `trials` and adaptive `capacity` specify
the internally allocated values buffer length. Each Monte Carlo call resets its
SplitMix64 source to `seed`. Empty `r[]` means independent inputs in the budget;
a nonempty `r[]` is the full correlation matrix. Multivariate `values[]` stores
one row of `m` outputs per trial. Work and output buffers are allocated internally.
