# Release notes

This file lists what is new for a user of each release.

## Unreleased

<!-- parts -->

These changes are in the repository after the last release:

- The R source package has no compiled-code warning in `R CMD check --as-cran`: the library is linked with hidden symbols and removed after the link, and `tools/check_cran.sh` fails when a compiled-code warning comes back or the shared library calls `exit` or `_exit`. The package date is the time of the last commit, so two builds give the same bytes. The maintainer address in `r/DESCRIPTION` is `kevin@justanyone.com`.

- The R package can be built as a self-contained source package for CRAN (`tools/build_cran.sh`). It holds the Rust source of the library and of its dependency and builds with no network.

- GitHub check: the gate runs with corrected tool versions in the updated shared image.

- Pages for C#, Fortran, Java and R: the reference part of the withdrawn `score_class` (`scoreClass`, `ScoreClass`) now says that it is withdrawn, and the example that called `scoreClass` is removed from the Java page. The gate checks that  <<cut 219 chars by kit>>
- Pages for Kotlin, PHP, Swift and Visual Basic say that each package is in preparation and name the page to use now.

- The C shared library no longer records the build folder. A program that links with it finds it where it is installed, on macOS and Linux, and the release archives are checked for this.
- The source package is built by `tools/python/build_sdist.sh`, which moves LICENSE-MIT, LICENSE-APACHE and NOTICE out of python/ for the build and puts them back. The workflow no longer copies them first, so the source package build no lon <<cut 83 chars by kit>>
- NOTICE now holds the licence text of each crate that a compiled package contains (`tools/third_party_notices.py`, checked by the gate). The wheel carries NOTICE with the licence files. libm is listed as MIT only, as its Cargo.toml says.
- The gate now requires gprbuild for the Ada build and tests, and reports the number of Ada tests that ran. gnatformat, gnatcheck and gnatprove remain optional. Two long Ada procedures were split into helpers; no result changed.
- CI: the gate and `release-ci.yml` test the unpacked crate package, as a user gets it. Tests of the repository itself (documents, lint, bibliography, sverif, links) are left out of the package.
- CI: the `gate` workflow runs on pushes to `main`, `dev-*` and `release/**`, on tags and on pull requests, not on each `task/...` branch push.
- Withdrawn: `score_class` (no clear free source for the class limits). Each call returns an error. See [docs/WITHDRAWN.md](docs/WITHDRAWN.md).
- Python: the workflow builds a source package (no built C library) and wheels for free-threaded Python 3.14t. Both are artifacts named `extra-...`; they are not on PyPI yet.
- Conformity assessment (Rust): the module `conformity` gives the conformity probability, acceptance limits, guard bands, decision rules, capability indices and the consumer and producer risk. See [docs/expansion/conformity-assessment-rs.md <<cut 46 chars by kit>>
- Comparisons: new module `comparison` with the scores En, zeta, z and z', degrees of equivalence, the chi-square consistency test, and consensus values with dark uncertainty (DerSimonian-Laird and Mandel-Paule). Rust only for now.
- Conformity and comparison functions in Go, Ada, Perl, MATLAB and Octave, JavaScript, the Excel add-in, C, Python, Fortran, C#, Java and R, with tests on the common reference files. COBOL and the Excel XLL follow.
- Perl, MATLAB and Octave: all conformity and comparison functions (21 each), with replay tests on the common reference files and a test that reads the C header. Ada has `Coverage_Region_Probability` now, with a replay test and a test that  <<cut 19 chars by kit>>
- Excel XLL and COBOL: all 21 conformity and comparison functions, with replay tests on `tests/data/comparison.tsv` and `tests/data/conformity.tsv` and a coverage test that reads the C header (`cobol/tools/check_coverage.sh`; the XLL harnes <<cut 3 chars by kit>>
- COBOL: a user page, `cobol/README.md`, tests for the multivariate, validation and region functions that the gate runs with GnuCOBOL (`cobc`), and the COBOL page in every Languages line.
- C archives: new archives for Windows on ARM64, and for x86-64-v3 and x86-64-v4 on Linux and Windows. The level builds do not use FMA and are replayed against the baseline results.
- SIMD: ARM64 batch functions now use NEON with the `simd` feature. Each lane has the bits of the scalar function. The gate requires the ARM64 compiler, Rust target, and QEMU.
- SIMD: the cargo feature `simd` (off by default) adds AVX2 kernels for the batch functions on x86-64, chosen at run time. Each lane has the bits of the scalar function. Without the feature the crate has no `unsafe` code.
- C library: a static and a shared library with a header file, 17 functions in `f64` and `f32`, C callbacks for models, and optional error details that the caller owns. Build it from a checkout. See [docs/c-api.md](docs/c-api.md).
- Go module: all 43 functions of the Rust crate. Build it from a checkout. See [docs/go.md](docs/go.md).
- Perl port: pure Perl with no outside dependency. The fixed and adaptive Monte Carlo drivers are missing. See [docs/perl.md](docs/perl.md).
- MATLAB and Octave binding over the C library. See [docs/matlab.md](docs/matlab.md).
- Excel add-ins: an Office add-in and an XLL add-in for Windows. See [docs/excel.md](docs/excel.md) and [docs/excel-xll.md](docs/excel-xll.md).

## Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## Rust 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New module `batch`: `type_b_rectangular_batch`, `type_b_triangular_batch`, `type_b_arcsine_batch` and `type_b_degrees_of_freedom_batch` take a slice and write a slice of results. Each lane has the same bits as the plain function. `batch_k <<cut 123 chars by kit>>
- No change to the other functions or their results.

## JavaScript and TypeScript 0.1.1 (2026-12-11)

First release of `@ricemath/gum` on npm.

- WebAssembly module with a JavaScript wrapper and TypeScript types.
- 43 calls, each in `f64` and `f32`.
- A checked example in [docs/wasm.md](docs/wasm.md).

## Python 0.1.1 (2026-12-11)

First release of `pyrmathgum` on PyPI.

- Python bindings over the C library, with `ctypes`.
- The same results as the Rust crate, bit for bit.
- Safe to call from many threads.
- A checked example in [docs/python.md](docs/python.md).

## Rust 0.1.1 (2026-12-08)

- Second release of the crate `ricemath-gum` on crates.io.
- The functions and results are the same as in 0.1.0.

## Rust 0.1.0 (2026-12-08)

First release of the crate `ricemath-gum` on crates.io.

- Measurement models use `Float`, `Scalar` and `Model`, for `f64` and `f32`. The only dependency is `libm`. The crate allocates nothing, has no unsafe code and works without the standard library (`no_std`, with the default `std` feature off <<cut 2 chars by kit>>
- First-order propagation: `combined_standard_uncertainty`, `combined_standard_uncertainty_correlated`, `combined_standard_uncertainty_covariance`.
- Model derivatives: `sensitivity_coefficients` with dual numbers, `mixed_derivatives` with jets, and `second_order_standard_uncertainty` for independent normal inputs.
- Degrees of freedom: `effective_degrees_of_freedom`, `type_b_degrees_of_freedom`.
- Distributions: `normal_cdf`, `normal_quantile`, `student_t_cdf`, `student_t_quantile`.
- Coverage and budgets: `coverage_factor`, `expanded_uncertainty`, `coverage_probability`, `uncertainty_budget`.
- Sampling and Monte Carlo: `uniform_open`, `sample`, `mc_summary`, `monte_carlo_fixed`, `monte_carlo_adaptive`. You give the random source and the work lists.
- All 21 functions and their public types are available at the crate root.
- A [validation report](docs/validation-report.json) shows that each of the 21 functions gives the expected results in both float types.

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 327 bytes)
