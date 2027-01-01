#!/usr/bin/env bash
set -euo pipefail
dbus-monitor --session "type='signal',interface='io.github.reiwand.Daemon1',member='StreamChanged'" \
  >"$WORK/resized.log" 2>&1 & pids+=($!)
read -r _ _ _ large < <(ctl stream TEST-14 320 180)
sleep 0.5
ctl screen TEST-14 --size 160x90
expect "s['outputs']['TEST-14']['width'], s['outputs']['TEST-14']['height']" "(160, 90)"
resized() { grep -A1 "member=StreamChanged" "$WORK/resized.log" | grep 'string "TEST-14"' >/dev/null; }
wait_for 10 resized || fail "no StreamChanged signal for the reduced stream: $(cat "$WORK/resized.log")"
read -r _ _ _ small < <(ctl stream TEST-14 320 180)
[ "$small" != "$large" ] || fail "a stream larger than its screen was kept"
"$BIN/probe" "$small" 10 | grep "frame 160x90" >/dev/null || fail "the reduced stream: $("$BIN/probe" "$small" 10)"
ctl screen TEST-14 --size 640x360
expect "s['outputs']['TEST-14']['width'], s['outputs']['TEST-14']['height']" "(320, 180)"
ctl release TEST-14 && expect "list(s['outputs'])" "[]"
echo "stream size limited to the screen checks passed"

"$BIN/reiwand-ctl" stream TEST-2 320 180 --wait >"$WORK/first.out" 2>&1 & first=$!; pids+=("$first")
"$BIN/reiwand-ctl" stream TEST-2 320 180 --wait >"$WORK/second.out" 2>&1 & second=$!; pids+=("$second")
for n in 1 2 3 4 5; do
  dbus-send --session --type=method_call --dest=io.github.reiwand.Daemon /io/github/reiwand/Daemon \
    io.github.reiwand.Daemon1.RequestStream string:GONE-$n uint32:64 uint32:64
done
wait_for 10 grep -q serial "$WORK/first.out" || fail "first claim: $(cat "$WORK/first.out")"
wait_for 10 grep -q serial "$WORK/second.out" || fail "second claim: $(cat "$WORK/second.out")"
read -r _ _ _ shared <"$WORK/first.out"
expect "s['outputs']['TEST-2']['clients']" 2
kill "$second"
wait "$second" || fail "stream --wait did not release its claim cleanly"
expect "s['outputs']['TEST-2']['clients']" 1
"$BIN/probe" "$shared" 10 | grep "frame 320x180" >/dev/null || fail "the stream did not survive one release"
kill -KILL "$first"
wait "$first" 2>/dev/null || true
expect "list(s['outputs'])" "[]"
echo "shared stream claim checks passed"

ctl stream TEST-3 160 90 >/dev/null
ctl set "$ROOT/tests/fixtures/green-64x32.png" -o TEST-3 --fit fit
ctl fit center && expect "s['outputs']['TEST-3']['fit']" center
expect "s['outputs']['TEST-3']['image'].endswith('green-64x32.png')" True
ctl fit tile -o TEST-3 && expect "s['outputs']['TEST-3']['fit']" tile
expect "s['outputs']['TEST-3']['image'].endswith('green-64x32.png')" True
if ctl background red 2>/dev/null; then fail "an invalid color was accepted"; fi
ctl background '#102030' -o TEST-3 && expect "s['outputs']['TEST-3']['background']" '#102030'
cp "$ROOT/tests/fixtures/green-64x32.png" "$WORK/green #1.png"
ctl set "file://$WORK/green%20%231.png" -o TEST-3
expect "s['outputs']['TEST-3']['image'].endswith('/green #1.png')" True
python3 - "$WORK/noise.png" <<'NOISE'
import os, struct, sys, zlib
width, height = 3000, 2000
rows = b"".join(b"\0" + os.urandom(width * 3) for _ in range(height))
chunk = lambda name, body: struct.pack(">I", len(body)) + name + body + struct.pack(">I", zlib.crc32(name + body))
header = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
data = chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(rows, 1)) + chunk(b"IEND", b"")
open(sys.argv[1], "wb").write(b"\x89PNG\r\n\x1a\n" + data)
NOISE
ctl set "$WORK/noise.png" -o TEST-3
python3 - "$WORK/seen" <<'WATCH' & fit_watch=$!; pids+=("$fit_watch")
import json, subprocess, sys
def call(member, *args):
    command = ["busctl", "--user", "--json=short", "call", "io.github.reiwand.Daemon", "/io/github/reiwand/Daemon"]
    reply = subprocess.run(command + ["io.github.reiwand.Daemon1", member, *args], capture_output=True, text=True)
    return json.loads(reply.stdout)["data"]
serial = 0
while True:
    serial, topics = call("WaitChanged", "tu", str(serial), "20000")
    if "state" in topics:
        shown = json.loads(call("GetState")[0])["outputs"].get("TEST-3", {}).get("shown_fit", "")
        open(sys.argv[1], "w").write(shown)
WATCH
for fit in stretch fit stretch fit; do
  ctl fit "$fit" -o TEST-3
  wait_for 5 grep -qx "$fit" "$WORK/seen" || fail "a client that follows the changes saw $(cat "$WORK/seen") for $fit"
done
kill "$fit_watch" && { wait "$fit_watch" 2>/dev/null || true; }
ctl release TEST-3 && expect "list(s['outputs'])" "[]"
echo "fit, background and file URI checks passed"

retry() { for _ in $(seq "$1"); do "${@:2}" && return 0; sleep 0.5; done; return 1; }
bus() {
  local iface=$1; shift
  busctl --user --json=short call io.github.reiwand.Daemon /io/github/reiwand/Daemon \
    "io.github.reiwand.$iface" "$@"
}
out() { python3 -c "import json, sys; d = json.load(sys.stdin)['data']; print(eval(sys.argv[1]))" "$1"; }
reply() { bus "${@:2}" | python3 -c "import json, sys; r = json.loads(json.load(sys.stdin)['data'][0]); print(eval(sys.argv[1]))" "$1"; }
finished() { [ "$(reply "r['job']['state']" Daemon1 GetJob t "$1")" = "done" ]; }
idle() { [ "$(reply "len([j for j in r['jobs'] if j['state'] in ('queued', 'running')])" Daemon1 ListJobs)" = 0 ]; }
signalled() { grep -A4 "member=$1" "$WORK/library-signals.log" | grep "$2" >/dev/null; }
refused() { if bus "${@:2}" >"$WORK/refused.out" 2>&1; then fail "accepted: $*"; fi; grep -q "$1" "$WORK/refused.out" || fail "$*: $(cat "$WORK/refused.out")"; }
denied() {
  if dbus-send --session --print-reply --dest=io.github.reiwand.Daemon /io/github/reiwand/Daemon \
    "io.github.reiwand.$2" "${@:3}" >"$WORK/denied.out" 2>&1; then fail "accepted: $*"; fi
  grep -q "$1" "$WORK/denied.out" || fail "$*: $(cat "$WORK/denied.out")"
}
