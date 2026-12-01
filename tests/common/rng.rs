//! The random source of the fixtures: `SplitMix64`, shared by the test files that draw random
//! numbers (`#[path = "common/rng.rs"] mod rng;` in a file that starts with `#![cfg(test)]`).
//!
//! `tools/oracle/sampling.py` holds the same generator for the oracle; `tests/models.rs`
//! (seed) checks it against the rows `splitmix64`. A test file that needs the trait
//! `ricemath_gum::sampling::RandomSource` implements it for [`SplitMix64`] with `next`.

/// The `SplitMix64` generator: a 64-bit state that grows by `0x9E37_79B9_7F4A_7C15` for each
/// output, and an output mix of that state.
#[derive(Clone, Debug)]
pub(crate) struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    /// A generator whose state is `seed`.
    pub(crate) fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// The next output.
    pub(crate) fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}
