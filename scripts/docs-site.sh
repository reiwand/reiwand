#!/usr/bin/env bash
set -euo pipefail
command -v pandoc >/dev/null || { echo "docs-site: pandoc is needed" >&2; exit 1; }
exec python3 -I "$(dirname "$0")/docs-site.py" "${1:?usage: $0 <out-dir>}"
