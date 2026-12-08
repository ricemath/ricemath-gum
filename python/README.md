# pyrmathgum

Measurement uncertainty (GUM and Monte Carlo) for Python. The package calls the
C library of the Rust crate `ricemath-gum` through ctypes; each platform wheel
holds that library in `pyrmathgum/_lib/`. No runtime dependency.

```sh
pip install pyrmathgum
```

```python
import pyrmathgum as g

print(g.coverage_factor(0.95, 10.0))
```

Licence: MIT OR Apache-2.0. Source and documentation:
https://github.com/ricemath/ricemath-gum-rust (see `docs/python.md`).
