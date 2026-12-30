# Release notes

This file lists what is new for a user of each release.

## Unreleased

- A review runs only the gate steps of the languages that its change touches: with `SKYBUILD_REVIEW_BASE` set to the base commit, `tools/gate.sh` runs `tools/gate_scope.py` and leaves out the other languages' steps; a failing step makes the whole gate run. The merge gate runs every step, as before.
