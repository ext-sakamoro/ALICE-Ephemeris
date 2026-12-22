#!/usr/bin/env bash
# The reference digest checks print how many cases they compared; libtest captures
# that output on a pass, so this runs them with --nocapture and counts the lines.
# 4 calls: law_ids (REFERENCE, TEST), law_ids_earth_orientation and law_ids_sunmoon
# (REFERENCE each). A missing line, or one that compared 0, fails.
set -euo pipefail
log=$(mktemp)
cargo test --locked --test law_ids --test law_ids_earth_orientation --test law_ids_sunmoon \
  -- --nocapture 2>&1 | tr -d '\r' | tee "$log"
grep -E '^(REFERENCE|TEST) digests: ' "$log" || true
n=$(grep -cE '^(REFERENCE|TEST) digests: [1-9][0-9]* compared over [1-9][0-9]* bytes$' "$log" || true)
echo "law digest count lines: $n of 4"
[ "$n" -eq 4 ]
