#!/usr/bin/env bash
# Every chapter links to the crates that hold its code on GitHub, e.g.
#   https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/code/hello-world/v3
# The online book contains only the chapters, so relative links such as (../code/hello-world) would be broken there.
# This script fails on relative code links and on links to code folders that do not exist.
set -euo pipefail
cd "$(dirname "$0")/.."

base="https://github.com/raphaelbauer/learn-rust-with-tests/tree/main/"
failed=0

if grep -nE '\]\(\.\./code/' book/*.md; then
  echo "relative code links (above) are broken in the online book: link to ${base}code/… instead"
  failed=1
fi

# Placeholders such as code/<chapter> in the template are skipped: the pattern does not match "<".
for link in $(grep -ohE "\(${base}code/[A-Za-z0-9_./-]+\)" book/*.md | tr -d '()' | sort -u); do
  path="${link#"$base"}"
  if [ ! -e "$path" ]; then
    echo "missing: $path"
    failed=1
  fi
done

if [ "$failed" -eq 0 ]; then
  echo "all code links ok"
fi
exit "$failed"
