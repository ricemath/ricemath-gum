# ricemath-gum C library

The C99 interface is declared in `include/ricemath_gum.h`. See [the C API page](../docs/c-api.md)
for build steps, functions, errors and caller-owned buffers.

## Number types

The plain functions take `double`; the `_f32` functions take `float` and give `float`.
For example, `rm_gum_normal_cdf_f32(0.0f, &out, NULL)` gives `0.5f`.

The `_ratio` functions take `rm_ratio`, with signed 64-bit `num` and `den` fields.
A zero denominator is an error. A rounded form converts each ratio once to `double` and
returns `double`. An integer that cannot be held exactly in `double` is an error.
An exact form returns a reduced `rm_ratio`; a result outside its fields is an error.
For example, `rm_gum_z_score_ratio((rm_ratio){12,1}, (rm_ratio){10,1},
(rm_ratio){1,2}, &out, NULL)` gives `{4,1}`.

The `_i64` functions take `int64_t` and return the same type as `_ratio`.
`rm_gum_z_score_i64(12, 10, 2, &out, NULL)` gives `{1,1}`.
An `int32_t` fits in these arguments without loss. These forms are needed because C silently
converts an `int64_t` to `double`, including integers above 2^53 that lose a bit.
For instance, `rm_gum_normal_cdf_i64(9007199254740993, &out, NULL)` reports an input error.

[The C number-form list](../docs/c-number-forms.tsv) names every indexed function and the
reason for each unavailable form. Pointer, record, array and callback interfaces retain
existing forms: converting their storage needs a separate buffer contract. Functions absent
from the C interface and forms marked `-` in the shared list have no new entry points.
The plain and `float` functions retain their existing signatures and results.
