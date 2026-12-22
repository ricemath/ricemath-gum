p = 'python/tests/test_pyo3_wheel.py'
t = open(p).read()
a = t.index('PLATFORMS = (')
b = t.index(')\n', a) + 2
t = t[:a] + '''PLATFORMS = (
    "name: linux-x86_64, os: ubuntu-24.04,",
    "name: linux-aarch64, os: ubuntu-24.04-arm,",
    "name: musllinux-x86_64, os: ubuntu-24.04,",
    "name: musllinux-aarch64, os: ubuntu-24.04-arm,",
    "name: macos-x86_64, os: macos-15-intel,",
    "name: macos-arm64, os: macos-15,",
    "name: windows-x64, os: windows-2025,",
    "name: windows-arm64, os: windows-11-arm,",
)
''' + t[b:]
t = t.replace('then maturin-action builds the same platforms', 'then the maturin module builds the template platforms')
t = t.replace('    _check("PyO3/maturin-action@" in text, "maturin-action is not used")\n', '    _check("python -m maturin build" in text, "the maturin module does not build")\n')
t = t.replace('    _check("command: build" in text, "maturin-action does not only build")\n', '')
open(p, 'w').write(t)
d = 'docs/ci-template.md'
s = open(d).read()
s = s.replace('## Layers a library may lack', '''## Values of ricemath-gum

| Name | Value |
| --- | --- |
| `LIB_CRATE` | `ricemath-gum` |
| `LIB_CAPI_PACKAGE` | `ricemath-gum-capi` |
| `LIB_CAPI_FILE` | `ricemath_gum_capi` |
| `LIB_HEADER` | `ricemath_gum.h` |
| `LIB_WASM_PACKAGE` | `ricemath-gum-wasm` |
| `LIB_PYTHON_PACKAGE` | `pyrmathgum` |
| `LIB_REPLAY_EXAMPLE` | `fixture_results` |

The wheel of this library holds the C library in `pyrmathgum/_lib/`.
Each build in `wheels.yml` builds the C library, then runs `tools/python/stage_lib.py`.
The replay test is `python/tests/test_replay.py`.

## Layers a library may lack''', 1)
open(d, 'w').write(s)
