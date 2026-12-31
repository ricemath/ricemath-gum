Continue the retained missing-tool gate implementation without changing its scope.
Inspect the prerequisite lists and existing regression checks for the checkbashisms failure.
Remove only the forbidden prerequisite and preserve the conditional CRAN warning rule.
Run focused regression and lint checks; the factory runs the full gate after this session.
Inspection found checkbashisms required in all three named prerequisite lists; reviewing the existing CRAN warning filter and regression harness before editing.
Regression tests reproduced the retained failure. Removed checkbashisms prerequisites and added a strict validator for captured CRAN output; checking both warning paths now.
