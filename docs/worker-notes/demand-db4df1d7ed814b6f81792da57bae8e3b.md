I will read PLAN.md and the existing Python README test, then inspect the worked examples page and gate’s Python step.
I will add a focused page test, adjust only any incorrect Python example, and add the changelog part.
I will run the Python test and relevant lint/build steps without running the whole gate, as instructed.
Added python/tests/test_examples_page.py with heading-specific failures, absent-docs skip, missing-page failure, and output comparison. The gate already includes python/tests/ in its pytest command, so no gate edit is needed. Next I will join changelog parts and run the focused test and Python lint.
The focused pytest correctly reached the first example but failed because target/release C library is absent; lint found complexity and formatting issues in my new test. I will split validation into small helpers, format it, then build the C library and rerun the focused test.
