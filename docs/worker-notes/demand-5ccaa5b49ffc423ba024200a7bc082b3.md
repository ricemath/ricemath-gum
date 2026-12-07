I will extend the independent fresh-point generator and replay tests for deterministic exports.
I will preserve the existing dispatches and bounds and leave stochastic completeness disabled.
I will check target-rounded argument uniqueness against every spec data table, then regenerate points.
I will validate with focused Rust tests and the configured gate, and update the D2 report.
Confirmed the initial fresh replay fails for missing deterministic rows; generator has 34 groups but Rust dispatches eight. Adding field-wise replay, contribution/budget buffers and deterministic covariance outputs.
Field dispatch and deterministic matrix references are written. Focused compilation identified a missing Scalar import (fixed); the default isolated Python lacks mpmath, so I am locating the installed oracle interpreter before regeneration.
New Rust dispatch compiles and passes focused Clippy. Offline uv setup hit a read-only shared cache; using installed Python/package paths instead. Corrected summary rank formulas from the repository specification before generating references.
Gate reached lint checks and exposed generator complexity violations; split the field formulas and table decoders without exemptions. Oracle interpreter has mpmath but lacks sympy, so installed package discovery continues offline.
No installed SymPy package was found. Made the fresh generator self-contained with independent mpmath formulas and high-precision numerical analytic derivatives; generation is running without network or production changes.
The expanded duplicate check caught previously reused shape/region inputs; replaced those arguments and restarted generation. Focused tests now also verify nonfinite references fail explicitly and mathematical infinities match exactly.
Generated replay exposed numerical differentiation noise for exact zero higher partials. Added exact polynomial-degree zero rules rather than altering bounds. Added table field-inventory assertions so a missing result/buffer reference cannot silently reduce coverage.
Field-inventory checks and sorted summary buffer checks are implemented. Added an offline duplicate-only generator mode; the gate is running with writable task-specific temp/cache directories outside the checkout.
The corrected table has 520 field rows across 36 exports. Added explicit true/equality validation cases and large finite propagation terms; D2 report now distinguishes all deterministic results from seven remaining Monte Carlo-group names.
