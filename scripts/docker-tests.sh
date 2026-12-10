#!/usr/bin/env bash
# Runs the tests that need a running Docker daemon.
# They are marked #[ignore = "needs Docker"] so a plain `cargo test --workspace` skips them.
# The script finds every crate that contains such a test and runs only its ignored tests.
# (Other #[ignore]d tests in the book, e.g. "work in progress" tests in the Maths chapter,
# are deliberately unfinished and are NOT run here.)
set -euo pipefail
cd "$(dirname "$0")/.."

packages=()
for crate in $(grep -rl 'ignore = "needs Docker"' code --include='*.rs' | cut -d/ -f1-3 | sort -u); do
  name=$(sed -n 's/^name = "\(.*\)"/\1/p' "$crate/Cargo.toml" | head -1)
  packages+=(-p "$name")
done

echo "running Docker tests in: ${packages[*]}"
cargo test "${packages[@]}" -- --ignored
