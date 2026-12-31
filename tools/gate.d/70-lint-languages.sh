# One lint script for the languages other than Rust and Python. A missing tool is an error.
step "Lint: languages other than Rust and Python"
sh tools/lint.sh --all
