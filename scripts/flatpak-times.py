#!/usr/bin/env python3
import os
import shutil
import subprocess
import sys

OLD = 946684800


def tracked(root):
    out = subprocess.run(
        ["git", "-c", f"safe.directory={root}", "-C", root, "ls-files", "-s", "-z"],
        check=True, capture_output=True,
    ).stdout
    files = {}
    for entry in out.split(b"\0"):
        if not entry:
            continue
        head, path = entry.split(b"\t", 1)
        files[path] = head.split(b" ")[1]
    return files


def kept(listing):
    files = {}
    with open(listing, "rb") as f:
        for entry in f.read().split(b"\0"):
            if entry:
                blob, path = entry.split(b"\t", 1)
                files[path] = blob
    return files


def children(files):
    found = {}
    for path in files:
        parts = path.split(b"/")
        for i in range(1, len(parts)):
            found.setdefault(b"/".join(parts[:i]), set()).add(parts[i])
    return found


def keep(root, listing, target):
    now = tracked(root)
    if not os.path.isfile(listing):
        shutil.rmtree(target, ignore_errors=True)
        before = now
    else:
        before = kept(listing)
    same = changed = 0
    for path, blob in now.items():
        full = os.path.join(root.encode(), path)
        if before.get(path) == blob and os.path.lexists(full) and not os.path.islink(full):
            os.utime(full, (OLD, OLD))
            same += 1
        else:
            changed += 1
    now_dirs, before_dirs = children(now), children(before)
    for folder, names in now_dirs.items():
        full = os.path.join(root.encode(), folder)
        if before_dirs.get(folder) == names and os.path.isdir(full) and not os.path.islink(full):
            os.utime(full, (OLD, OLD))
    kept_build = "since the kept build" if os.path.isfile(listing) else "with no kept build"
    print(f"{same} files unchanged {kept_build}, {changed} new or changed")


def record(root, listing):
    os.makedirs(os.path.dirname(listing), exist_ok=True)
    with open(listing + ".new", "wb") as f:
        for path, blob in tracked(root).items():
            f.write(blob + b"\t" + path + b"\0")
    os.replace(listing + ".new", listing)


def main():
    root = os.path.realpath(os.path.join(os.path.dirname(__file__), ".."))
    if len(sys.argv) == 4 and sys.argv[1] == "keep":
        keep(root, sys.argv[2], sys.argv[3])
    elif len(sys.argv) == 3 and sys.argv[1] == "record":
        record(root, sys.argv[2])
    else:
        sys.exit("usage: flatpak-times.py keep LIST TARGET | record LIST")


main()
