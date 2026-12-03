Port the normal, sampling, and second-order Rust APIs into the six assigned Go files.
Write fixture replays and property tests first, then preserve Rust validation and arithmetic order.
Use only repository sources and standard-library Go; run focused race tests and the project gate.
The required worker notes are the sole additional path beyond the six task files.
Tests now cover all five fixture functions, both float types, Rust properties, and validation ordering; next verify they fail before adding implementations.
