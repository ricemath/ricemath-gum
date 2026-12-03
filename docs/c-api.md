# C library

`capi/` is a thin layer over the Rust crate: it has no formulas of its own and
copies each result with the bits of the Rust result. It allocates nothing and
keeps no shared state. The library is not published.

## Build and link

Build the static and shared libraries from the repository root:

```sh
cargo build --release -p ricemath-gum-capi
```

For a `no_std` static library, with the target installed, the gate uses:

```sh
cargo rustc --offline --locked -j 2 --release -p ricemath-gum-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
```

That archive is `target/thumbv7em-none-eabihf/release/libricemath_gum_capi.a`.
It includes a panic handler that spins on this bare-metal target.
On Linux, compile a C99 program with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_gum_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link and run with the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_gum_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

Include `ricemath_gum.h`. Its declarations are generated from the C boundary:

```sh
python3 -I tools/gen_capi.py
```

The gate checks the header with `--check`; do not edit it by hand.

## Names, arguments and results

`rm_gum_<function>` uses `double`; `rm_gum_<function>_f32` uses `float`.
Arguments follow the Rust function's order. Each slice becomes a pointer followed
by its `size_t <name>_len`; each callback is followed by its `void *` context.
Then comes `out`, pointing to one result, and finally optional `detail`.
The three helpers `rm_gum_error_kind`, `rm_gum_error_kind_name` and
`rm_gum_version` have no detail argument.

The table lists the 17 functions without their `rm_gum_` prefix. Slice notation
below means pointer plus length. All entries have both floating-point variants;
scalar results have the variant's number type.

| Rust module | Function | Arguments before `out` and `detail` | Result |
|---|---|---|---|
| `combine` | `combined_standard_uncertainty` | `c[]`, `u[]` | Combined standard uncertainty |
| `combine` | `combined_standard_uncertainty_correlated` | `c[]`, `u[]`, `r[]` | Combined standard uncertainty |
| `combine` | `combined_standard_uncertainty_covariance` | `c[]`, `v[]` | Combined standard uncertainty |
| `welch` | `effective_degrees_of_freedom` | `c[]`, `u[]`, `nu[]` | Effective degrees of freedom |
| `welch` | `type_b_degrees_of_freedom` | `relative_uncertainty` | Type B degrees of freedom |
| `normal` | `normal_cdf` | `z` | Cumulative probability |
| `normal` | `normal_quantile` | `p` | Standard normal quantile |
| `student_t` | `student_t_cdf` | `t`, `nu` | Cumulative probability |
| `student_t` | `student_t_quantile` | `p`, `nu` | t quantile |
| `coverage` | `coverage_factor` | `p`, `nu` | Coverage factor |
| `coverage` | `expanded_uncertainty` | `u_c`, `p`, `nu` | Expanded uncertainty |
| `coverage` | `coverage_probability` | `k`, `nu` | Coverage probability |
| `sampling` | `uniform_open` | `uint64_t bits` | Uniform value in `(0, 1)` |
| `sampling` | `sample` | `distribution` pointer, `rng`, `rng_ctx` | One sample |
| `summary` | `mc_summary` | mutable `values[]`, `p` | `rm_gum_mc_summary_values` |
| `monte_carlo` | `monte_carlo_fixed` | `model`, `model_ctx`, `inputs[]`, `rng`, `rng_ctx`, `p`, mutable `x[]`, mutable `values[]` | `rm_gum_mc_summary_values` |
| `monte_carlo` | `monte_carlo_adaptive` | `model`, `model_ctx`, `inputs[]`, `rng`, `rng_ctx`, `p`, `uint32_t significant_digits`, mutable `x[]`, mutable `values[]` | `rm_gum_mc_result` |

Matrices `r` and `v` are row-major. The header gives exact C declarations;
[src/](../src/) and [spec/](../spec/) give the core input domains and errors.

`rm_gum_mc_summary_values` has six number fields: `mean`, `standard_uncertainty`,
`symmetric_low`, `symmetric_high`, `shortest_low`, `shortest_high`.
`rm_gum_mc_result` contains `summary`, `uint64_t trials`, `uint64_t batches` and
`numerical_tolerance`. The corresponding `_f32` structs use `float` fields and a
`rm_gum_mc_summary_values_f32` summary; the counts remain `uint64_t`.

## Distributions and callbacks

`rm_gum_distribution` contains `double a, b, c` and `int32_t kind` in that order.
`rm_gum_distribution_f32` uses `float` instead of `double`.
Only the parameter fields listed below are read; unused fields are ignored.

| Kind | Constant (`RM_GUM_DIST_` prefix) | `a` | `b` | `c` |
|---|---|---|---|---|
| 0 | `NORMAL` | mean | standard deviation | ignored |
| 1 | `RECTANGULAR` | lower bound | upper bound | ignored |
| 2 | `TRIANGULAR` | lower bound | mode | upper bound |
| 3 | `ARCSINE` | lower bound | upper bound | ignored |
| 4 | `STUDENT_T` | mean | scale | degrees of freedom |

`rm_gum_random_fn` returns a `uint64_t` random word from `void *ctx`.
The caller supplies the source and owns its seed and state.
`rm_gum_model_fn` returns a `double` from `(const double *x, size_t n, void *ctx)`;
`rm_gum_model_fn_f32` uses `float`. It receives `n` readable input values and must
not retain the pointer. Callbacks run on the calling thread and must not unwind
or throw across the boundary. Context pointers may be null when the callback
permits it. A null callback is an error.

Monte Carlo inputs are independent. `RM_GUM_MAX_INPUTS` is 64; a larger input
count is rejected. The caller provides `x` with exactly `inputs_len` elements and
`values` with space for the trials. Fixed Monte Carlo fills the entire values
slice; adaptive Monte Carlo uses it as a capacity and can return
`no_convergence` if it is exhausted. After sampling, `x` holds the last trial's
inputs. Successful summaries sort the completed model values in place (the
completed prefix for adaptive runs). Work buffers retain any core mutations on
error; do not assume that they are restored or fully populated.

## Model derivatives

`rm_gum_sensitivity_coefficients` and `rm_gum_mixed_derivatives` (also `_f32`)
accept an `rm_gum_taylor_fn` callback and context. They call the Rust derivative
functions with stack work buffers and support up to `RM_GUM_MAX_INPUTS` inputs.
The callback evaluates the model using seeded Taylor arithmetic, returns its
value and writes all nonconstant output coefficients. It must not unwind or
retain pointers. Context may be null. Ordinary numeric callbacks cannot be used.

For sensitivities, callback `x` contains `n` consecutive pairs `(value, derivative)`.
The callback writes one derivative to its `out`. The export writes `c_len` sensitivity
coefficients to `c` (`c_len` must equal `x_len`) and the model value to `out`.

For mixed derivatives, callback `x` contains `n` consecutive blocks of ten Taylor
coefficients, ordered `1, s, t, s², st, t², s³, s²t, st², t³`. The callback writes
the nine nonconstant coefficients (derivatives divided by the relevant factorials).
The export writes ten values to `out`, ordered `value, d_i, d_j, d_ii, d_ij, d_jj,
d_iii, d_iij, d_ijj, d_jjj`. Both direction indices start at zero; equal indices
are allowed. Errors preserve all output buffers. Detail may be null.

The second-order and budget exports also accept Taylor callbacks. Second-order
callbacks use the jet layout; budgets use the dual layout. Stack work supports
up to 64 inputs. Budget `r_len = 0` selects independent inputs.

## Additional C exports

Each function below also has an `_f32` export. Input slices have a pointer and
length, mutable slices have a pointer and capacity, and detail is last.
The generated header gives the full signatures. No numerical formula is
implemented at the boundary. Work and mutable slices retain core mutations
on error; scalar and fixed-record `out` are written only on success.

| Functions (prefix `rm_gum_`) | Result and buffers |
|---|---|
| `coverage_factor_trapezoidal`, `coverage_probability_trapezoidal`, `coverage_factor_arcsine` | scalar factor or probability |
| `coverage_region_probability`, `coverage_region_factor` | scalar, with `uint32_t m` dimension |
| `type_b_rectangular`, `type_b_triangular`, `type_b_arcsine`, `type_b_trapezoidal`, `type_b_curvilinear_trapezoidal` | scalar standard uncertainty |
| `relative_uncertainty_power_model` | scalar relative uncertainty from p, x, u |
| `uncertainty_contributions`, `contribution_shares` | combined uncertainty in out; caller contributions slice |
| `output_covariance`, `output_correlation` | caller matrix slice; uint32_t out set to zero |
| `type_a_evaluation` | out covers mean, standard_deviation, standard_uncertainty, degrees_of_freedom |
| `type_a_covariance_of_means`, `type_a_correlation` | scalar from paired x and y |
| `gum_validation` | out covers d_low, d_high, delta, passed (0 or 1) |
| `mc_multivariate_summary` | caller estimate and covariance slices; uint32_t out set to zero |
| `mc_coverage_region_factor` | scalar; caller work slice, as in Rust |
| `second_order_standard_uncertainty` | scalar; Taylor jet callback |
| `uncertainty_budget` | out covers y, combined_standard_uncertainty, effective_degrees_of_freedom, coverage_factor, expanded_uncertainty; caller c slice |
| `monte_carlo_fixed_correlated` | MC summary; numeric model and random callbacks, mean, covariance v, work and values slices |

Matrices are row-major. Multivariate observations contain m outputs per trial.
Work lengths follow the Rust APIs: correlated Monte Carlo needs n*n + 2*n
entries; MC region work needs m*m + n entries for n trials.
All non-context input pointers are required even for empty slices.


## Status and error details

Every fallible function returns `int32_t`: zero means success. An error with a
C argument position is `kind + 256 * (position + 1)`, where positions start at
zero and count pointers, lengths and contexts separately. Errors without an
argument position return the kind alone. For positioned errors, `(status >> 8) - 1`
recovers the position. A distribution parameter uses the position of the
`distribution` or `inputs` argument, rather than a struct field position.

| Kind | Constant (`RM_GUM_` prefix) | Name / meaning |
|---|---|---|
| 0 | `OK` | `ok`, success |
| 1 | `INVALID_INPUT` | `invalid_input`, core input error |
| 2 | `NO_VALUE` | `no_value`, no representable or valid result |
| 3 | `NO_CONVERGENCE` | `no_convergence`, iteration or buffer limit |
| 4 | `NULL_POINTER` | `null_pointer`, required pointer or callback is null |
| 5 | `PANIC` | `panic`, caught internal panic with `std` |
| 6 | `UNKNOWN_ERROR` | `unknown_error`, unknown core error variant |

These status codes are stable for the .NET, Java, Perl and Ada bindings.
`rm_gum_error_kind(status)` extracts the low byte; `rm_gum_error_kind_name(status)`
returns its static NUL-terminated name (`unknown` for an unrecognized kind).
`rm_gum_version()` returns the static NUL-terminated core version.
Do not free or modify either helper's string.

Each fallible call accepts a caller-owned `rm_gum_error_detail *` as its last
argument. Null is allowed and never causes an error. The struct is shared by the
f64 and f32 functions and has size 208 bytes on every supported target:

| Field | C type | Byte offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` repeats the returned status. `set` marks valid numeric fields using
`RM_GUM_DETAIL_EXPECTED` (1), `RM_GUM_DETAIL_FOUND` (2), `RM_GUM_DETAIL_INDEX` (4),
`RM_GUM_DETAIL_EXPECTED_VALUE` (8), `RM_GUM_DETAIL_FOUND_VALUE` (16).
No present error sets a number: `set` is 0 and numeric fields are zero.
`field` holds the core input name, while the status gives its C argument position.
For example, a distribution's `standard_deviation` keeps that name in `field`
but points to the distribution argument in the status. `reason` holds the core
reason, or fixed C text for a null pointer or panic. Both arrays contain
NUL-terminated UTF-8, truncated at a character boundary if necessary.
On success the entire detail struct is zero. Each call in progress needs its own
struct, aligned and writable, with no overlap with any other argument.

Success writes `*out`; an error preserves it. Required pointers must be nonnull,
even for empty slices. Nonnull pointers must be valid and aligned, and slices
must fit within one allocation with byte size at most `isize::MAX`.
Writable buffers and outputs must be disjoint from other arguments. The library
checks nulls, not arbitrary pointer validity or overlap. With `std`, an internal
Rust panic is caught and returns kind 5; this does not make callback unwinding
valid. The library has no stored error state and is thread-safe; callers must
provide separate writable buffers, callback state and detail structs for
concurrent calls.

## Example

[capi/examples/example.c](../capi/examples/example.c) uses caller coefficients,
SplitMix64 with seed 1, and a product model with normal and rectangular inputs.
The gate compiles it against both static and shared libraries and compares both
outputs with the following block.

<!-- expected output of capi/examples/example.c -->
```text
combined_standard_uncertainty: 0.509901951359279
effective_degrees_of_freedom: 10.284323337503
coverage_factor: 2.21981725366741
expanded_uncertainty: 1.13188914930601
monte_carlo_fixed: 19.9579258558221 5.8078261391498 10.4555324919106 29.6068260313873
coverage_factor_f32: 2.22814
normal_quantile: 257 1 invalid_input 0 p
```
