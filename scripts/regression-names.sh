#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
net=apps/reiwand-ctl/tests/net
numbers=$(jq -r 'keys[]' "$net/counters.json")
missing=()
for scene in scenes/*/scene.json; do
  name=scene-$(basename "$(dirname "$scene")")
  [ -f "$net/pictures/$name.png" ] || missing+=("$name has no reference picture")
  grep -qxF "$name" <<<"$numbers" || missing+=("$name has no stored counters")
done
for picture in "$net"/pictures/scene-*.png; do
  name=$(basename "$picture" .png)
  [ -f "scenes/${name#scene-}/scene.json" ] || missing+=("$name has a reference picture and no scene")
done
if [ "${#missing[@]}" -gt 0 ]; then
  printf '%s\n' "${missing[@]}" >&2
  echo "store it with scripts/regression.sh --bless, see docs/development/regression-net.md" >&2
  exit 1
fi
