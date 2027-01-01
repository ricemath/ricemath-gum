# Independent-check finding dispositions

This ledger supersedes the old four proposed work packets. It does not change the audit's
acceptance statements or assign a grade. `repaired` names the exact gap closed; a partial
repair leaves the stated remainder open. Tests are in `tests/sverif.rs` unless qualified.
No source page was fetched and no mutation campaign was run.

| Finding | Disposition and proof or remaining requirement |
|---|---|
| D1.27 | unavailable: pinned upstream API inventories, JCGM source texts and the papers named in `docs/sverif/report.md` are not supplied. The task forbids fetching pages. A package import is not a source read; no locator is invented. |
| D3.1 | repaired in part: `deterministic_argument_matrix_both_types` checks every retained deterministic real argument for NaN and both infinities with field names; `stochastic_argument_matrix_both_types` adds stochastic/multivariate arguments and buffer shapes. remaining: a complete per-signature matrix of finite extreme classes and buffer capacities. Existing finite-boundary and distribution-field tests remain active; do not mark the full statement yes yet. |
| D3.2 | repaired count-limit gap: `summary::count_guard_tests::oversized_count_without_large_buffers` checks the exact shared guard used by all three count conversions, including the inclusive upper limit and the first rejected count with each declared field/reason. No large buffer is created; the above-u32 count is unrepresentable on 32-bit usize. |
| D3.4 | repaired: `correlation_signed_zero_both_types` accepts mirrored +0/-0 off-diagonal entries and matches the independent-input answer in f32/f64. The test is active. |
| D3.22 | repaired count-limit gap: `cargo test --offline --locked -j 2 --lib oversized_count_without_large_buffers` exercises the same private checked conversion used by Type A observations, scalar summaries and multivariate trial counts. No numerical formula changed. |
| D6.1 | repaired in part: units are explicit on all 15 audited public types/traits and additional function contracts; `public_type_contract_sections` checks the type-local sections. remaining: item/member and binding-unit audit, including B2 links. |
| D6.2 | repaired in part: the types state unchecked construction and domain/infinity behavior; all 43 numerical functions state validation precedence and mutation effects. remaining: complete member and binding contracts (`B2`), checked against the language-specific signatures and tests. |
| D6.3 | remaining: binding-local source/locator/read metadata (B1) is not covered by the Rust metadata. Preserve truthful `read: none` and `missing`; copying an unread locator is forbidden. No new source was read. |
| D6.4 | remaining: binding item-local calculation-policy coverage (`B1`) must be linked to the corresponding Rust precision contract. Existing Rust policies remain unchanged; a type parameter alone is not evidence for the calculation policy. |
| D6.5 | repaired in part: 15 attached type/trait examples, individual Float constant examples and a VERSION example were added. `cargo test --offline --locked -j 2 --doc` compiles examples; `public_type_contract_sections` requires local examples. remaining: attached executable binding/member examples and their complete audit (B1). |
| D7.1 | repaired integrity gap: `python3 -I tools/oracle/data_manifest.py --check` covers 20 existing generated data files, 11 generator sources and the digest writer. `tools/check_fixtures.py` enforces it in the existing gate step. `additional_data_digest_detects_edits` proves edited bytes, unlisted tables and changed generator sources are rejected. No expected value or tolerance changed. |
| D7.3 | repaired stale count: `fresh_replay_covers_every_numerical_export`, `fresh_points_f32/f64`, `fresh_stochastic_f32/f64` and `fresh_multivariate_f32/f64` establish all 43 original exports. `python3 -I tools/sverif/fresh_points.py --check-duplicates` passes for its deterministic inventory. remaining: seven independent X absences, each explained in the final table of `docs/sverif/report.md`; stochastic duplicate-trace coverage is not claimed. |
| D7.4 | repaired on the inherited base: no sverif test is ignored. `nonfinite_reference_is_rejected` remains active; the new tests assert error fields and count-guard reasons. |
| D7.5 | repaired accounting on the inherited base: `failure_modes_map_to_killing_tests` retains the named counterexamples and historical mutant evidence. A new mutation run is forbidden by this task; none is claimed. |
| D7.7 | remaining current-head validation: the factory must run `tools/gate.sh` and observe exit 0 with final line `GATE GREEN`. The current packet explicitly forbids the whole gate in this session; focused checks are recorded in the worker note. This is not evidence that the gate has passed on this head. |
| Historical XLL runtime SKIPPED | unavailable in this verification: Rust replay cannot establish Excel runtime assertions. The old runtime restriction is recorded in `docs/sverif/report.md`; no runtime evidence is invented. |
| F2, F3, F4 | repaired on the inherited base, as recorded in `docs/sverif/report.md`. No new production regression was demonstrated. `nonfinite_reference_is_rejected` and the active replay tests preserve their available local evidence; historical gate results are not current-head results. |

The next repository repair must finish D3.1's finite-extreme/buffer matrix and D6's
binding/member documentation and examples. These are still implementable repository work;
they are not misclassified as missing external input. Keep the current partial fixes,
unchanged numerical tables/tolerances and active tests when completing that work.
