#!/usr/bin/env bash
# Every chapter links to the crates that hold its code, e.g. (../code/hello-world/v3).
# This script fails if any of those links points to a folder that does not exist.
set -euo pipefail
cd "$(dirname "$0")/.."

missing=0
for link in $(grep -ohE '\(\.\./code/[A-Za-z0-9_./-]+\)' book/*.md | tr -d '()' | sort -u); do
  path="book/${link}"
  if [ ! -e "$path" ]; then
    echo "missing: $link"
    missing=1
  fi
done

if [ "$missing" -eq 0 ]; then
  echo "all code links ok"
fi
exit "$missing"
