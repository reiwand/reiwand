#!/usr/bin/env bash
set -euo pipefail
declare ROOT examples
declare -A size_own=([campfire]=23000000 [kabe]=1300000)
packed=0
for size_file in "$examples"/*.wpak; do
  size_name=$(basename "$size_file" .wpak) size_bytes=$(stat -c %s "$size_file")
  size_room=${size_own[$size_name]:-}
  if [ -z "$size_room" ]; then packed=$((packed + size_bytes)); continue; fi
  [ "$size_bytes" -lt "$size_room" ] || fail "the example scene $size_name takes $size_bytes bytes, and its limit is $size_room"
done
count=$(grep -l '"kind": "scene"' "$ROOT"/scenes/*/manifest.json | wc -l)
((packed < 409600 && count >= 5)) ||
  fail "the example scenes without a limit of their own take $packed bytes, and there are $count"
