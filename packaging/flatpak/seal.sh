#!/bin/sh
set -eu
manifest=${1:?usage: $0 <manifest>}
dir=$(dirname "$manifest")
sealed=$dir/sealed-$(basename "$manifest")
cp "$manifest" "$sealed"
sed -n 's|^ *path: \(\.\./\.\./target/[^ ]*\.tar\)$|\1|p' "$manifest" | while IFS= read -r tar; do
  file=$dir/$tar
  test -f "$file" || { echo "$file is missing: run packaging/flatpak/sources.sh first" >&2; exit 1; }
  sum=$(sha256sum "$file" | cut -d' ' -f1)
  sed -i "s|^\( *\)path: $tar\$|&\n\1sha256: $sum|" "$sealed"
done
grep -q '^ *sha256: ' "$sealed" || { echo "$manifest names no local tar to seal" >&2; exit 1; }
echo "$sealed"
