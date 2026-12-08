# Milestone GUM-MS-RELEASE-9c2e90de: Release: the next version

- GUM-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB | npm package @ricemath/gum: ship the .wasm, load() with no argument, npm publish job (trusted publishing) | a0404a3c384aebcf105018053c05f9a1a77a182d
- GUM-PYTHON-PYO3-PYRMATHGUM | Python pyrmathgum by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - GUM-PYTHON-PYO3-PYRMATHGUM-1 | pyrmathgum pyo3: Cargo package python/pyo3 and exception classes that match _errors.py | 4179ffa295c8e329ea1d582425a5e67d4efec402
    - GUM-PYTHON-WHEEL-PYRMATHGUM | Python wheel pyrmathgum: the Rust C library inside a platform wheel, import package pyrmathgum, gate step, wheel workflow | da535174a8f3c8cc391fff8ea62dc72b39a75810
  - GUM-PYTHON-PYO3-PYRMATHGUM-2 | pyrmathgum pyo3: every public function with the same names, parameters and defaults, plus the import switch and stubs | 4ee1fb9823e50d921a90db4238f745a8378eaba7
  - GUM-PYTHON-PYO3-PYRMATHGUM-3 | pyrmathgum pyo3: bit-equal replay, maturin wheel with the gate wheel step, CI workflow and docs | b0a9f175ab0254862b306c42889a22bd3ae9fb03
