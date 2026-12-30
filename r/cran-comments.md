# cran-comments for ricemathgum 0.1.1 (first submission, not uploaded)

Build the package with `tools/build_cran.sh`; the gate step `tools/check_cran.sh` checks it.

## Check results

`R CMD check --as-cran --no-manual` on Linux (R 4.5.2, rustc 1.100): 0 errors, 1 warning, 1 note.
The check runs with HOME and CARGO_HOME in empty folders and, where the box allows it, with no network.
The check variables `_R_CHECK_CRAN_INCOMING_`, `_R_CHECK_CRAN_INCOMING_REMOTE_` and
`_R_CHECK_FORCE_SUGGESTS_` are set to false, because they need the network or the package index.

## Warnings and notes

1. WARNING, top-level files: "A complete check needs the 'checkbashisms' script." The build box has no
   `checkbashisms`. `configure` and `configure.win` use plain POSIX sh only. This is the only warning.
2. Compiled code: no WARNING. The package links the static library with hidden symbols
   (`-Wl,--gc-sections -Wl,--exclude-libs,ALL` on GNU ld and lld, `-Wl,-dead_strip` on macOS, chosen by
   `configure`), and removes `libgumcapi.a` after the link. The shared library has no undefined `exit` or
   `_exit`; `tools/check_cran.sh` checks this with `nm -D --undefined-only`.
   Plainly: `abort` is still in the shared library. It comes from the panic runtime of Rust. The C
   functions catch panics at the boundary: `call` in `capi/src/lib.rs` runs each function under
   `catch_unwind` (the default `std` feature). Three functions do not call Rust code that can panic
   (`rm_gum_error_kind`, `rm_gum_error_kind_name` and `rm_gum_version`).
3. NOTE, compilation flags: `-mno-omit-leaf-frame-pointer` comes from the R build flags of the box, not
   from this package.

## Size and Rust

The source package is about 260 KB (less than the 10 MB limit). It holds the Rust source of the library
and the vendored source of its only dependency (libm, MIT), packed with xz in `src/rust/vendor.tar.xz`.
The build needs no network and installs no tool. Cargo runs offline with at most 2 jobs and writes only in
the package folder; the work files are removed after the build. `inst/AUTHORS` names the authors and
licences of the included Rust code.
