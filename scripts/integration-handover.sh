#!/usr/bin/env bash
set -euo pipefail
declare BIN WORK
"$BIN/probe" --slow-source 40 >"$WORK/slow.out" & handover_source=$!; pids+=("$handover_source")
wait_for 10 grep -q "^serial" "$WORK/slow.out" || fail "no stream from the slow source"
handover_serial=$(sed -n 's/^serial //p' "$WORK/slow.out")
handover_links() { [ "$(pw-link -l | awk '/^[^ ]/ { ours = /^reiwand.SLOW:/ } ours && /[|]->/' | wc -l)" = "$1" ]; }
"$BIN/probe" "$handover_serial" 30 --hold >/dev/null 2>&1 & handover_first=$!; pids+=("$handover_first")
wait_for 10 grep -q "^allocating" "$WORK/slow.out" || fail "the slow source was not asked for buffers"
"$BIN/probe" "$handover_serial" 20 >"$WORK/handover.out" 2>&1 & handover_second=$!; pids+=("$handover_second")
wait_for 3 handover_links 2 || fail "the second reader was not linked: $(pw-link -l)"
[ "$(grep -c "^allocating" "$WORK/slow.out")" -lt 4 ] || fail "the buffers were ready before the first reader left"
kill "$handover_first" && { wait "$handover_first" 2>/dev/null || true; }
wait "$handover_second" || fail "a reader got buffers without memory when another left: $(cat "$WORK/handover.out")"
kill "$handover_source" && { wait "$handover_source" 2>/dev/null || true; }
for handover_gap in 0.2 2; do
  : >"$WORK/slow.out"
  "$BIN/probe" --slow-source 40 >"$WORK/slow.out" & handover_source=$!; pids+=("$handover_source")
  wait_for 10 grep -q "^serial" "$WORK/slow.out" || fail "no stream from the slow source"
  handover_serial=$(sed -n 's/^serial //p' "$WORK/slow.out")
  "$BIN/probe" "$handover_serial" 30 --hold >/dev/null 2>&1 & handover_first=$!; pids+=("$handover_first")
  wait_for 10 grep -q "^allocating" "$WORK/slow.out" || fail "the slow source was not asked for buffers"
  kill "$handover_first" && { wait "$handover_first" 2>/dev/null || true; }
  sleep "$handover_gap"
  "$BIN/probe" "$handover_serial" 20 >"$WORK/handover.out" 2>&1 ||
    fail "no picture $handover_gap s after the only reader left: $(cat "$WORK/handover.out")"
  kill "$handover_source" && { wait "$handover_source" 2>/dev/null || true; }
done
echo "reader that leaves while the buffers are made checks passed"
