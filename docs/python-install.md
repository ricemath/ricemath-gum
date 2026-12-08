# Install pyrmathgum

## Install from PyPI

Run this command:

```sh
pip install pyrmathgum
```

The package needs Python 3.11 or later.
It has no runtime dependency.
The wheel has the tag `cp311-abi3`.
One wheel works with Python 3.11 and with later versions on the same platform.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathgum
```

On Windows:

```bat
py -m venv .venv
.venv\Scripts\activate
pip install pyrmathgum
```

## Check the install

Run this code.
It uses the example of the package README.

```python
import pyrmathgum as g

u_c = g.combined_standard_uncertainty([1.0, 2.0], [0.3, 0.2])
k = g.coverage_factor(0.95, 10.0)
print(f"u_c = {u_c:.6f}")
print(f"k = {k:.6f}")
```

It prints these lines:

```text
u_c = 0.500000
k = 2.228139
```

## Build from source

Use this procedure when no wheel matches your platform.
The steps are for Linux.

1. Install the Rust toolchain that `rust-toolchain.toml` names (the `stable` channel).
   The crates need Rust 1.85 or later.
2. Install `maturin` (version 1.7 or later and before 2).
3. Build the C library in the root folder of the repository:

   ```sh
   cargo build --release --locked -p ricemath-gum-capi
   ```

4. Copy the C library into the package:

   ```sh
   python3 tools/python/stage_lib.py
   ```

5. Build the wheel with the command of `tools/gate.sh`:

   ```sh
   cd python
   maturin build --release --locked --offline --compatibility linux \
     --target-dir ../target/pyo3 --out ../target/wheels
   ```

6. Install the wheel:

   ```sh
   pip install ../target/wheels/pyrmathgum-*.whl
   ```

The option `--offline` stops network use.
Fetch the Rust crates before you run the command.
On macOS and Windows, `tools/python/stage_lib.py` copies the `.dylib` file or the `.dll` file.

## Use your own C library

The package loads a C library through `ctypes`.
It looks in this order:

1. The file that the environment variable `RICEMATH_GUM_LIB` names.
2. The folder `_lib/` next to `_native.py` (an installed wheel).
3. The folder `target/release/` of the repository.

The file name is `libricemath_gum_capi.so` on Linux.
It is `libricemath_gum_capi.dylib` on macOS and `ricemath_gum_capi.dll` on Windows.
When `RICEMATH_GUM_LIB` is set, the package uses only that file.
Set it to the full path of a library that you built:

```sh
RICEMATH_GUM_LIB=target/release/libricemath_gum_capi.so python3 -c "import pyrmathgum"
```

## Error when no library is found

When no library file exists, `import pyrmathgum` raises `LibraryNotFoundError`.
It is a subclass of `OSError`.
The message names the value of `RICEMATH_GUM_LIB`, the wheel library and the repository library.
It has this form:

```text
C library not found: RICEMATH_GUM_LIB=None; wheel <path>; checkout <path>
```

## Uninstall

Run this command:

```sh
pip uninstall pyrmathgum
```
