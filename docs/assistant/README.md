# Assistant function catalog

`functions.json` describes the plain public functions of `pyrmathgum`, including native functions.
Precision and other forms belong to their base entry. `questions.tsv` supplies 50 user questions;
the checker requires the intended function among the first three search results.

Units are symbolic because the library accepts quantities in caller-chosen units: `Q` is a common
measurand unit, `X_i` an input unit, and `Y_i` an output unit (`Y` for a scalar output). Products and
quotients describe covariance and sensitivity units. `1` means dimensionless. `not applicable`
marks callbacks, text and workspace rather than a physical quantity.

Facts come from `docs/pages/functions.md`, the Python API documentation, `spec/`, and the function
bibliography. A source key preserves the bibliography attribution without claiming its text was
read. `derivation` refers to the repository's stated mathematical method or formula; `definition`
marks a defined quantity. These labels add no external citation or newly read source. Missing
citations remain recorded in the existing bibliography gap lists.

Examples are JSON data, with these adapters for the Python calling conventions:

- `{"kind": 1, "a": 1, "b": 3}` builds a rectangular `Distribution` record.
- `{"random_bits": 2305843009213693952}` supplies a deterministic random callback.
- `{"model": "identity"}`, `dual_identity`, and `jet_identity` select identity callbacks for the
  plain, dual and jet model conventions. No code from JSON is evaluated.
- `{"zeros": 20000}` allocates a caller-owned zero-filled example buffer.

Records use named fields. Examples of functions that fill caller buffers include those buffers in
their result, alongside `return` when the call also returns a quantity. Unit-returning wrappers
have no numerical result beyond their filled buffers. The withdrawn `score_class` entry records
only its documented `NoValueError`; it has no score-value example.

With the compiled C library available, run:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathgum --write
PYTHONPATH=python python3 tools/check_assistant.py pyrmathgum --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathgum
```

`--write` updates example results and the identical `python/pyrmathgum/assistant.json` copy.
Review changed results against the function documentation before accepting them. The gate checks
both source access and access through `importlib.resources.files("pyrmathgum")` in an installed wheel.
