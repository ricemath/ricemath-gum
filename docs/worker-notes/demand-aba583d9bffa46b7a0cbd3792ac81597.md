Continue the retained WebAssembly implementation at the current head.
Reproduce the review gate failure and correct formatting within wasm/.
Run focused WebAssembly tests, target build, import inspection, and the project gate.
Keep all existing acceptance criteria and leave git writes to the launcher.
Reproduced cargo fmt failure at the output_covariance test call; applied only rustfmt’s required layout.
Focused wasm tests passed: 5 tests, including f64/f32 bit comparisons and invalid-call behavior. The required ABI document is absent; add it within the named scope.
