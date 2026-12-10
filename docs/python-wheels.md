# pyrmathgum wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel on each platform below.
It uses `PyO3/maturin-action`.
Each wheel is an abi3 wheel for Python 3.11 and later.
The Python tag is `cp311` and the ABI tag is `abi3`.

| Operating system | CPU | Runner | Wheel platform tag |
|---|---|---|---|
| Linux (glibc) | x86_64 | `ubuntu-24.04` | `manylinux_*_x86_64` |
| Linux (musl) | x86_64 | `ubuntu-24.04` | `musllinux_1_2_x86_64` |
| Linux (glibc) | aarch64 | `ubuntu-24.04-arm` | `manylinux_*_aarch64` |
| Linux (musl) | aarch64 | `ubuntu-24.04-arm` | `musllinux_1_2_aarch64` |
| macOS | x86_64 | `macos-15-intel` | `macosx_11_0_x86_64` |
| macOS | arm64 | `macos-15` | `macosx_11_0_arm64` |
| Windows | AMD64 | `windows-2022` | `win_amd64` |

The workflow sets `manylinux: auto` for the glibc wheels, so `maturin` chooses the glibc version.
The workflow sets no minimum glibc version.
It sets `MACOSX_DEPLOYMENT_TARGET` to `11.0`, so the macOS wheels need macOS 11.0 or later.
A wheel with `py3-none` tags is not built.
On Linux the C library is built in the maturin container by `before-script-linux`.
The script runs in a subshell, so maturin still starts in the folder `python/`.
For a musl target (`CARGO_BUILD_TARGET` contains `musl`) the script sets `RUSTFLAGS` with `-C target-feature=-crt-static` for this build only, because rustc builds no `cdylib` for musl with a static C runtime.
`tools/check_wheels_before_script.py` fails the gate when a `before-script-linux` value uses `cd` outside a subshell.

## What is inside a wheel

- The compiled pyo3 module `pyrmathgum/_native_pyo3.abi3.so` on Linux and macOS (a `.pyd` file on Windows).
- The C library of `capi/` in `pyrmathgum/_lib/`.
- The ctypes layer: `_native.py`, `_functions.py` and `_errors.py`.
- `__init__.py` and the stub file `__init__.pyi`.
- The marker file `py.typed`.
- The files `LICENSE-MIT` and `LICENSE-APACHE` and a software bill of materials for the pyo3 module.

`import pyrmathgum` takes each function that the compiled module has from that module.
The other functions (those with a Python callback) come from the ctypes layer.
The ctypes layer is used for all functions when the compiled module cannot be imported.
To see which layer is in use, read [python-notes.md](python-notes.md).

## Dependencies

The package has no runtime dependency.
The `dependencies` list in `python/pyproject.toml` is empty.
The build needs `maturin` 1.7 or later and before 2.

## Source distribution

No workflow step builds a source distribution.
To build from source, see [python-install.md](python-install.md).

## How the workflow runs

The workflow starts on a tag that begins with `v` and on a manual start.
Each job builds the C library, builds the wheel and installs it in a fresh virtual environment.
Linux musl jobs stop after the build, because a musl wheel does not run on the glibc runner.
The other jobs run `python/tests/test_replay.py` against the installed wheel.
The workflow keeps the wheels as workflow artifacts.
It has no upload step and uses no secret.
