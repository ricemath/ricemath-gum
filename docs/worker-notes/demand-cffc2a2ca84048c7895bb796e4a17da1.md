# Worker notes: GUM-C-LIBRARY-NAME-HAS-NO-BUILD-FOLDER

- Plan: the gate was red only on `cargo fmt --check` for capi/tests/soname_linux.rs.
- Done: build.rs (SONAME / install name) and the release workflow checks are already in the branch.
- Action: formatted soname_linux.rs with rustfmt; fmt check is now clean.
- Next: run the focused soname test, then commit. Changelog line and docs sentence are checked after that.
