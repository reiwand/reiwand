#!/bin/bash
set -euo pipefail
cache=$HOME/.cache/ci-apt
mirrors=${CI_APT_MIRRORS:-/etc/apt/apt-mirrors.txt}
sources=${CI_APT_SOURCES:-/etc/apt/sources.list.d}
patience=${CI_APT_PATIENCE:-240}
brief=${CI_APT_BRIEF:-90}
mkdir -p "$cache/partial"
sudo chown _apt:root "$cache/partial"
sudo rm -f /var/lib/man-db/auto-update
printf 'Acquire::Retries "5";\nAcquire::http::Timeout "30";\nAcquire::https::Timeout "30";\n' |
  sudo tee /etc/apt/apt.conf.d/80ci >/dev/null
elsewhere() {
  if [ -f "$mirrors" ] && [ "$(grep -c . "$mirrors")" -gt 1 ]; then
    echo "::warning::leaving the mirror $(head -n 1 "$mirrors" | cut -f 1)"
    sudo sed -i 1d "$mirrors"
  elif grep -rqs 'http://[a-z0-9.-]*\.archive\.ubuntu\.com' "$sources"; then
    echo "::warning::leaving the regional mirror for archive.ubuntu.com"
    sudo sed -i 's#http://[a-z0-9.-]*\.archive\.ubuntu\.com#http://archive.ubuntu.com#g' "$sources"/*
  fi
}
try() {
  local limit=$1 n
  shift
  for n in 1 2 3; do
    timeout "$limit" "$@" && return 0
    echo "::warning::$1 $2 $3 did not finish in $limit s (try $n of 3)"
    sudo dpkg --configure -a || true
    elsewhere
  done
  return 1
}
try "$brief" sudo apt-get update
try "$patience" sudo DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
  -o Dir::Cache::Archives="$cache" -o APT::Keep-Downloaded-Packages=true "$@"
sudo rm -rf --one-file-system "$cache/partial" "$cache/lock"
sudo chown -R "$(id -u):$(id -g)" "$cache"
