# Worker notes: GUM-C-LIBRARY-NAME-HAS-NO-BUILD-FOLDER

- Plan: the gate was red only on `cargo fmt --check` for capi/tests/soname_linux.rs.
- Done: build.rs (SONAME / install name) and the release workflow checks are already in the branch.
- Action: formatted soname_linux.rs with rustfmt; fmt check is now clean.
- Ran `cargo test --offline --locked -p ricemath-gum-capi --test soname_linux`: 2 passed.
- Checked: CHANGELOG.md has the user line; docs/c-api.md mentions the install name.
- Last: committing the fmt fix. The full gate was not run here (time limit); the factory runs it.
