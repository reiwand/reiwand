#!/usr/bin/env bash
set -euo pipefail
DIR=${1:?usage: $0 <dir with flatpak-repo-<arch>.tar>}
APP=io.github.reiwand.Reiwand
BUNDLES=(x86_64:reiwand.flatpak aarch64:reiwand-aarch64.flatpak)
WORK=$(mktemp -d)
trap 'rm -rf --one-file-system "$WORK"' EXIT

pids=()
for pair in "${BUNDLES[@]}"; do
  arch=${pair%%:*} bundle=${pair#*:}
  mkdir "$WORK/$arch"
  tar -C "$WORK/$arch" -xf "$DIR/flatpak-repo-$arch.tar"
  ref=$(ostree refs --repo="$WORK/$arch/repo" | grep -m1 "^app/$APP/$arch/")
  flatpak build-bundle "$WORK/$arch/repo" "$DIR/$bundle" --runtime-repo=https://flathub.org/repo/flathub.flatpakrepo \
    --arch="$arch" "$APP" "${ref##*/}" &
  pids+=("$!")
done
for pid in "${pids[@]}"; do wait "$pid"; done
