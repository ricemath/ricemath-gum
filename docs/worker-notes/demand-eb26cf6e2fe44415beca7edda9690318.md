Implement the dual-number sensitivity row within its three assigned code/spec/test paths.
Read the repository plan and contracts, then add replay and algebra/property tests first.
Demonstrate missing-item failure before implementation, then validate with the declared gate.
Keep generated fixtures and shared infrastructure unchanged; record progress here as required.
Tests first failed on the two missing public items; implemented dual arithmetic, Scalar, and checked sensitivity evaluation. Next: format and run focused tests, then gate.
Focused tests passed (109 rows, 3 error rows, 77 route-X rows per type); gate found only items-after-statements in tests. Moved the model declaration and used the shared seeded RNG for random algebra checks; rerunning gate.
Completed: gate exited 0 with GATE GREEN; all default/no-default-feature tests, doctests, clippy, fixture/spec checks and microcontroller no_std build passed. Base comparison limits changes to the assigned three files plus this required worker note; shared and generated files remain unchanged.
