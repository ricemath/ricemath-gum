# ricemath-gum for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-gum/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-gum/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-gum/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-gum/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-gum/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-gum/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-gum/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-gum/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-gum/blob/main/vb/README.md)

The PHP package calls the C library of this project (`capi/`, header `capi/include/ricemath_gum.h`)
with the FFI extension of PHP. The class `RiceMath\Gum\Gum` holds one static method for each
function of the C header. A C function with the suffix `_f32` is the method with the suffix `F32`:
it works in `float`. The package needs PHP 8.2 or later with `ext-ffi`. It has no other package.

## Install

The package is not on Packagist. Copy the `php/` folder of this repository into your project and
build the C library with cargo:

```text
cargo build --release -p ricemath-gum-capi
```

Then use a Composer path repository in the `composer.json` of your project (change the path to
the folder that you copied):

```json
{
  "repositories": [{ "type": "path", "url": "../ricemath-gum/php" }],
  "require": { "ricemath/gum": "*@dev" }
}
```

Run `composer update` to link the package. Put the C library where the loader finds it (see
"Find the C library").

## Use

```php
<?php
declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Gum\Gum;
use RiceMath\Gum\GumException;

$u = Gum::combinedStandardUncertainty([3.0, 4.0], [1.0, 1.0]);
echo "u = $u\n";
printf("k = %.4f\n", Gum::coverageFactor(0.95, 10.0));
try {
    Gum::combinedStandardUncertainty([1.0], [-1.0]);
} catch (GumException $e) {
    echo $e->kind->name, ' ', $e->field, "\n";
}
```

Output:

```text
OUTPUT_HERE
```

The first call finds the combined standard uncertainty of two inputs: the square root of
(3 * 1)^2 + (4 * 1)^2 is 5. The second call gives the coverage factor for a coverage probability
of 0.95 and 10 degrees of freedom. The third call has a negative standard uncertainty, so it fails.

## Turn on the FFI extension

PHP runs FFI only when the setting `ffi.enable` allows it. The default value is `preload`: FFI
works in a command line program, but a web server (PHP-FPM or Apache) may use FFI only from a
preloaded script. You have two choices:

1. Set `ffi.enable=1` in `php.ini`. Then each script can use FFI. This is simple, but it lets
   each script of the server load any shared library.
2. Keep `ffi.enable=preload`. Set `opcache.preload` to a script of yours that loads the classes
   of this package (for example with `require_once` for each file in `php/src/`), and call the
   functions from your own code. Preloading needs OPcache and a restart of the server after each
   change.

Use `php -d ffi.enable=1 your_script.php` to test a script on the command line.

## Find the C library

The loader tries these places in order:

1. the environment variable `RICEMATH_GUM_LIB` (a path to the shared library);
2. the folder `lib/` of the package (`php/lib/libricemath_gum_capi.so`; the name is
   `libricemath_gum_capi.dylib` on macOS and `ricemath_gum_capi.dll` on Windows);
3. the system search of the operating system, with the plain library name.

When none of them works, the loader throws a `GumException` that names each place that it tried.

## Errors

A function that fails throws a `RiceMath\Gum\GumException`. Read these fields:

- `kind`: a value of the enum `ErrorKind` (`InvalidInput`, `NoValue`, `NoConvergence`,
  `NullPointer`, `Panic`, `UnknownError`, `Loader`).
- `position`: the zero-based position of the argument that caused the error, or `null`.
- `field`: the name of the input that was not valid, or an empty text.
- `reason`: a short text that tells why.
- `expected`, `found`, `index`, `expectedValue`, `foundValue`: more facts of the C error detail.
  Each is `null` when the library did not set it.

## Read a result with a standard uncertainty

A Monte Carlo call (`monteCarloFixed`, `monteCarloAdaptive`, `mcSummary`) returns an object that
holds the `mean` and the `standardUncertainty` of the result, in the unit of the quantity, and the
ends of two coverage intervals. The object `McResult` also holds `trials`, `batches` and
`numericalTolerance`: the note that tells how exact the numbers are. All other calls return plain
numbers, lists, or small arrays. A function that gives two numbers (a value and its uncertainty)
returns them in a list in the order that its section gives.

<!-- functions:begin -->
<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
