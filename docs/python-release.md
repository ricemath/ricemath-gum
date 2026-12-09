# Releasing pyrmathgum to PyPI

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them when a tag
`py-v<version>` is pushed. It uses PyPI trusted publishing: no token and no secret.

## Version

The Python package version follows the crate version: `version` in `python/pyproject.toml` equals
`version` in the root `Cargo.toml`, and the gate checks this. The first PyPI release is 0.1.1 and its
tag is `py-v0.1.1`.

## One-time setup: the trusted publisher

The PyPI trusted publisher must exist before the first tag. Add it on PyPI with these fields:

- PyPI project: `pyrmathgum`
- Owner: `ricemath`
- Repository: `ricemath-gum`
- Workflow: `wheels.yml`
- Environment: `pypi`

## Release steps

1. Bump `version` in `python/pyproject.toml` together with the crate version (the publish job fails
   if it does not equal the tag).
2. Merge the change to the main branch.
3. Push the tag `py-v<version>` on the main branch, for example `py-v0.1.1`.
4. The workflow builds the wheels for all platforms, checks the version and the file names in
   `dist`, and publishes them with `pypa/gh-action-pypi-publish`.

A tag `v*` (the Rust crates) does not start this workflow. A manual run (`workflow_dispatch`)
only builds the wheels and does not publish.
