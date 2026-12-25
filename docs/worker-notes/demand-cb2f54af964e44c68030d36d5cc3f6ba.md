Start: gate fact is golangci-lint cache mkdir failure (env). Check gate.sh for golangci usage; fix by setting cache dir.
Set GOLANGCI_LINT_CACHE default to target/golangci-lint-cache in gate.sh:488; golangci-lint run clean. Done.
