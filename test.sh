#!/usr/bin/env bash

set -euo pipefail

for file in tests/*.rs; do
    [ -e "$file" ] || continue
    t=$(basename "$file" .rs)
    cargo test --test "$t" -- --test-threads=1
done
