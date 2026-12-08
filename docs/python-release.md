# Releasing pyrmathgum to PyPI

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them when a tag
`py-v<version>` is pushed. It uses PyPI trusted publishing: no token and no secret.

## One-time setup: the trusted publisher

The PyPI trusted publisher must exist before the first tag. Add it on PyPI with these fields:

- PyPI project: `pyrmathgum`
- Owner: `ricemath`
- Repository: `ricemath-gum`
- Workflow: `wheels.yml`
- Environment: `pypi`

## Release steps

1. Bump `version` in `python/pyproject.toml` (the publish job fails if it does not equal the tag).
2. Merge the change to the main branch.
3. Push the tag `py-v<version>` on the main branch, for example `py-v0.1.0`.
4. The workflow builds the wheels for all platforms, checks the version and the file names in
   `dist`, and publishes them with `pypa/gh-action-pypi-publish`.

A tag `v*` (the Rust crates) does not start this workflow. A manual run (`workflow_dispatch`)
only builds the wheels and does not publish.
