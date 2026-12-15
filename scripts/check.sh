#!/usr/bin/env bash
# Runs the same checks as CI. Use before committing.
# Runs under bash on Linux and macOS, and under Git Bash or WSL on Windows.
set -euo pipefail

cd "$(dirname "$0")/.."

# Windows installs often provide only `python`, so fall back to it when `python3` is missing.
PYTHON="${PYTHON:-$(command -v python3 || command -v python)}"

cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features

"$PYTHON" scripts/planning/planning.py check
"$PYTHON" -m unittest discover -s scripts/planning -p 'test_*.py'

"$PYTHON" scripts/source/check_source.py
"$PYTHON" scripts/source/check_nesting.py
"$PYTHON" scripts/source/check_mut_self.py
"$PYTHON" -m unittest discover -s scripts/source -p 'test_*.py'

"$PYTHON" scripts/agents/forum.py lint
"$PYTHON" -m unittest discover -s scripts/agents -p 'test_*.py'
