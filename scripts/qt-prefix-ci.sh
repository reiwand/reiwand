#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
scripts/ci-apt.sh gettext libgl-dev libegl-dev libpipewire-0.3-dev libepoxy-dev libdrm-dev libgbm-dev \
  libva-dev libavcodec-dev libavformat-dev libavfilter-dev libswscale-dev libmount-dev
scripts/qt-prefix.sh "${1:-/opt/reiwand/qt}"
