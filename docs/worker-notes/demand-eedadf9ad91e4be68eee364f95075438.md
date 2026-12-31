I will trace the two retained documentation-test failures to the inventory format and expected sources.
I will keep changes within the packet scope and preserve all existing API behavior.
I will run the focused sverif tests and relevant lint/check steps, not the full gate.
Resolved the review findings by adding source ledger entries for ExactNumber, Fraction, and ExactNumber members.
Both retained sverif documentation tests pass; rustfmt and Clippy pass.
The direct lint checker initially lacked its joined baseline; parts join succeeded and lint standard v1 reports ok.
Next: confirm the final diff and leave the run record.
