Fix the assistant checker and resource test lint findings from the author post-check.
Preserve the existing assistant metadata and checker behavior.
Run focused Python tests, lint, and assistant gate steps; the factory runs the full gate.
Reproduced checker type and refurb findings; replaced callbacks and dict merge with standard operators and narrowed optional loader and record conversion.
Installed-wheel resource and assistant contract tests passed. Pyright needed an explicit named-tuple dictionary result type; added the cast without changing runtime behavior.
