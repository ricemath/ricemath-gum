# ricemath-gum for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-gum/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-gum/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-gum/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-gum/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-gum/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#vb)

The Java binding calls the C library (`capi/`, header `capi/include/ricemath_gum.h`) through the
Java foreign function API. It needs Java 22 or later (the tests ran on Java 25). The class
`com.ricemath.gum.Gum` holds one static method for each function of the C header. A function of
the C header with the suffix `_f32` is the overload of the same method that takes `float`.

## Dependency

Until the package is on Maven Central, build it from the source. Use a copy of this repository (Java 22 or later):

```text
cargo build --release -p ricemath-gum-capi
mkdir -p out/classes
javac --release 22 -d out/classes $(find java/src/main/java -name '*.java')
jar --create --file out/ricemath-gum.jar -C out/classes .
```

Put `out/ricemath-gum.jar` on the class path of your program. Set the system property `ricemath.gum.lib` to the path of the C library, for example `-Dricemath.gum.lib=target/release/libricemath_gum_capi.so`.
The environment variable `RICEMATH_GUM_LIB` also works.

When the package is on Maven Central, this command installs it:
Maven (Java 22 or later):

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-gum</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-gum:0.1.2'
```

The jar from Maven Central will include the C library for Linux x86_64 and aarch64, macOS x86_64 and aarch64,
and Windows x86_64. No separate C library installation is needed on these platforms.
Windows aarch64 is not bundled. The Java binding has no Java dependencies.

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
3. a copy packed in the jar at `native/<os>-<arch>/<file>`;
4. the system library path (`ricemath_gum_capi`).

The loader maps `amd64` to `x86_64` and `arm64` to `aarch64`. It extracts the matching
resource to a private temporary directory, loads it, and unloads and removes it at JVM shutdown.
If no place works, the first call throws an error that names the platform and
`ricemath.gum.lib`, and lists each place that was tried. Build the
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

## C API coverage

Each function of the C header has a Java method. `CoverageTest` compares the header with
`Gum` and fails if a function has no method. `errorKind(code)` returns the numeric C error
kind and `errorKindName(code)` returns its C name, including `"ok"` for a successful status.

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

The gate also checks Maven metadata against `Cargo.toml`, builds a jar with the `jar` tool,
and runs all four tests using that jar with no library override or library search path.
It checks an unsupported platform error and verifies that extraction files are removed at shutdown.
The gate downloads nothing and needs no Maven plugins.

`.github/workflows/maven.yml` builds the native libraries on the same five runners as
`c-release.yml`, packages them with Maven, and replays the assembled jar on each runner.
A manual run builds and tests only. A matching `v<version>` tag can publish from the
`maven-central` environment after every replay passes. It requires the environment secrets
`MAVEN_CENTRAL_USERNAME`, `MAVEN_CENTRAL_PASSWORD` (Central user token credentials),
`MAVEN_GPG_PRIVATE_KEY` (an armored signing key) and `MAVEN_GPG_PASSPHRASE`.
An existing version on Maven Central is skipped. No credentials are needed for manual runs.

## Conformity and comparison

`Gum.conformityProbability`, `Gum.conformityDecision`, `Gum.enNumber`, `Gum.zetaScore`, `Gum.degreeOfEquivalence`,
`Gum.consensusDersimonianLaird` and the other functions of the C library page are static methods, for `double` and `float`.
An absent limit is `null`. The rule is `Gum.Rule`, the score kind is `Gum.Kind`, the class is `Gum.ScoreClass`.
A function with several results returns an array. Example: `Gum.enNumber(1.0, 2.0, 0.0, 2.0)` is 0.35355339.
A rejected input throws `GumException`.
