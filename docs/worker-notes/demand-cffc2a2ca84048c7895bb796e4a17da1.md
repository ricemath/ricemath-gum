# Worker notes: GUM-C-LIBRARY-NAME-HAS-NO-BUILD-FOLDER

- Plan: add capi/build.rs (SONAME / install_name), a Rust test under capi/tests/ that reads readelf -d and checks NEEDED, two steps in .github/workflows/c-release.yml (name check, relocated run), one doc line in docs and CHANGELOG.d.
- Run only the focused test for capi and the YAML/parse check; skip the whole gate (time limit).
