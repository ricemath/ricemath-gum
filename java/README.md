# ricemath-gum for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-gum/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-gum/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-gum/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-gum/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#vb)

The Java binding calls the C library (`capi/`, header `capi/include/ricemath_gum.h`) through the
Java foreign function API. It needs Java 22 or later (the tests ran on Java 25). The class
`com.ricemath.gum.Gum` holds one static method for each function of the C header. A function of
the C header with the suffix `_f32` is the overload of the same method that takes `float`.

## Use

```java
import com.ricemath.gum.Gum;

double u = Gum.combinedStandardUncertainty(new double[] {3.0, 4.0}, new double[] {1.0, 1.0});
// u is 5.0: the square root of (3 * 1)^2 + (4 * 1)^2
```

Run a program with `--enable-native-access=ALL-UNNAMED`.

## Find the C library

The loader tries these places in order:

1. the system property `ricemath.gum.lib` (a path to the shared library);
2. the environment variable `RICEMATH_GUM_LIB` (a path);
3. a copy packed in the jar at `/com/ricemath/gum/native/`;
4. the system library path (`ricemath_gum_capi`).

If no place works, the first call throws an error that lists each place that was tried. Build the
library with `cargo build --release -p ricemath-gum-capi`; the file is
`target/release/libricemath_gum_capi.so` (`.dylib` on macOS, `.dll` on Windows).

## Errors

A call that the library rejects throws `GumException` (unchecked). `kind()` gives an `ErrorKind`
(`INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR`).
`position()`, `field()`, `reason()`, `expected()`, `found()`, `index()`, `expectedValue()` and
`foundValue()` give the error detail of the C library; a field the library does not give is `null`
(or an empty text, or -1 for the position).

## Threads

The calls keep no shared state: every call has its own memory arena and its own error detail.
Several threads may call at the same time. `ThreadsTest` does this with 4 threads.

## Functions that have no Java method

Each function of the C header has a Java method, except these two. `CoverageTest` compares the list
of the header with the methods of `Gum` and fails if a function has neither a method nor a reason here.

- `rm_gum_error_kind`: the Java class `ErrorKind` and `GumException.kind()` give the kind of an error.
- `rm_gum_error_kind_name`: `ErrorKind.name()` gives the name of the kind.

## Tests and the gate

`tools/gate.sh` runs `tools/java_check.sh`. It compiles the Java code with `javac -Xlint:all
-Werror` (a warning is an error) and runs four tests from the repository root:

| Test | What it proves |
| --- | --- |
| `CoverageTest` | each function of the C header has a Java method |
| `ReplayTest` | the rows of `tests/fixtures/values.tsv` and `values_f32.tsv` give the same values as the other bindings |
| `ErrorsTest` | the named errors: kind, input name, message, and the codes of `ErrorKind` |
| `ThreadsTest` | 4 threads get exact results and their own errors |

The fixtures are made by `tools/oracle`, not typed by hand. The foreign function calls are
"restricted" methods of Java; the check turns that one lint off and the tests run with
`--enable-native-access`.
