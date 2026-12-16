#!/usr/bin/env python3
import sys
from pathlib import Path

MARK = b"reiwand-version-stamp:"
ROOM = 128 - len(MARK)

version = sys.argv[1].encode()
if not version:
    sys.exit(0)
if len(version) >= ROOM:
    sys.exit(f"version {sys.argv[1]} is longer than {ROOM - 1} bytes")
for name in sys.argv[2:]:
    path = Path(name)
    data = path.read_bytes()
    if data.count(MARK) != 1:
        sys.exit(f"{name}: expected one version stamp, found {data.count(MARK)}")
    at = data.index(MARK) + len(MARK)
    path.write_bytes(data[:at] + version.ljust(ROOM, b"\0") + data[at + ROOM:])
