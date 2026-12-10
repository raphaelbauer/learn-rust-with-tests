#!/usr/bin/env bash
# Runs the acceptance tests that need a running Docker daemon.
# They are marked #[ignore = "needs Docker"] so a plain `cargo test --workspace` skips them.
# (Other #[ignore]d tests in the book, e.g. "work in progress" tests in the Maths chapter,
# are deliberately unfinished and are NOT run here.)
set -euo pipefail
cd "$(dirname "$0")/.."

packages=()
for dir in code/scaling-acceptance-tests/v*; do
  packages+=(-p "scaling-acceptance-tests-$(basename "$dir")")
done

cargo test "${packages[@]}" -- --ignored
