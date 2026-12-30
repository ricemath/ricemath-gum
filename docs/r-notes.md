# R package: how to make a CRAN source package

These are the steps that `tools/build_cran.sh` and `tools/check_cran.sh` run for the R package
`ricemathgum`. The same steps work for another library that has a C API and a Rust crate. The parts that
change for each library are marked **[change]**.

## Steps

1. **Package files.** Copy the R code, the man pages, the tests and `NAMESPACE` from `r/`, and the C
   wrapper (`r/src/gum.c`, `r/src/gum_impl.h`) into a staging folder. Copy `r/cran/DESCRIPTION`,
   `LICENSE`, `AUTHORS`, `configure`, `Makevars.in` and `Makevars.win`.
   **[change]** the package name, the file names of the C wrapper and the copied folders.
2. **Crate source.** Copy the Rust source of the library and of its C API crate (`capi/`), with the
   workspace `Cargo.toml` (members reduced to the C API crate) and `Cargo.lock`.
   **[change]** the crate names and folders.
3. **Vendor.** Run `cargo vendor --offline --locked`, delete `.cargo-ok` files, and pack the vendored
   crates with xz into `src/rust/vendor.tar.xz`. Each dependency is an MIT, Apache or other licence:
   list it in `inst/AUTHORS`.
   **[change]** the dependencies and their authors and licences; check each licence in its `Cargo.toml`.
4. **Build the archive.** Run `R CMD build --no-build-vignettes --no-manual` on the staging folder.
   Set `Packaged:` in `DESCRIPTION` to the date of the last commit, and set every file time to it.
   Pack again with fixed order, owner and times, so that two runs give the same bytes.
   **[change]** nothing, unless the library has vignettes or a manual.
5. **Configure.** `configure` checks that `cargo` and `rustc` are present and that `rustc` is at least
   the version in `MIN_RUSTC`. It then links a small test library with each of the linker options
   (GNU ld and lld first, then macOS) and writes `src/Makevars` from `src/Makevars.in` with the first
   option that links. Without any, it writes no option.
   **[change]** `MIN_RUSTC`, and the C library name in `Makevars.in`.
6. **Build the library.** `src/Makevars` builds `libgumcapi.a` offline with `cargo rustc --offline
   --locked --release --crate-type staticlib`, then the `cleanlib` target removes it after the shared
   library is linked.
   **[change]** the crate name in `-p`, the library file name, and the system libraries on the
   `PKG_LIBS` line (`-ldl -lpthread -lm` on Linux; the Windows list in `Makevars.win`).
7. **Check.** Run `R CMD check --as-cran --no-manual` in an empty home and cargo folder, with no
   network. A WARNING for compiled code fails the check. Run `nm -D --undefined-only` on the built
   shared library: no `exit` and no `_exit`.
   **[change]** nothing, unless the library must call `exit`.
8. **Size.** The archive must be at most 10 MB.

## Points to check for each library

- The C wrapper catches panics at each boundary. Rust `abort` is still in the shared library, from the
  panic runtime, and is stated in `cran-comments.md`.
- The maintainer address: `r/DESCRIPTION` and `r/cran/DESCRIPTION` use the address the owner gives.
- Nothing is uploaded: the build and check are offline and the archive is only written to disk.
