#!/usr/bin/env bash
set -euo pipefail
declare ROOT WORK glow s11
ctl clear -o TEST-11
expect "s['outputs']['TEST-11']['kind'], s['outputs']['TEST-11']['blank'], s['outputs']['TEST-11']['previous']" "('color', True, True)"
shown "$s11" 0 0 0
ctl restore -o TEST-11
expect "s['outputs']['TEST-11']['kind'], s['outputs']['TEST-11']['blank'], s['outputs']['TEST-11']['item']" "('scene', False, '$glow')"
shown "$s11" 0 0 255
ctl clear -o TEST-11 && shown "$s11" 0 0 0
ctl prop set tint '#00ff00' -o "item:$glow"
[ "$(ctl prop get tint -o "item:$glow")" = '"#00ff00"' ] || fail "a scene on no screen did not keep its value: $(ctl prop ls -o "item:$glow")"
ctl restore -o TEST-11 && shown "$s11" 0 255 0
ctl prop set tint '#ff0000' -o "item:$glow" && shown "$s11" 255 0 0
ctl prop reset -o "item:$glow" && shown "$s11" 0 0 255
if ctl restore -o TEST-11 2>"$WORK/restore.err"; then fail "restore with nothing removed"; fi
grep -q "no earlier wallpaper" "$WORK/restore.err" || fail "restore message: $(cat "$WORK/restore.err")"
cp "$ROOT/tests/fixtures/green-64x32.png" "$WORK/gone.png"
ctl lib import "$WORK/gone.png" --wait >/dev/null && ctl set "$WORK/gone.png" -o TEST-11 && ctl lib rm "$WORK/gone.png"
expect "s['outputs']['TEST-11']['blank'], s['outputs']['TEST-11']['previous']" "(True, True)"
ctl restore -o TEST-11 && expect "s['outputs']['TEST-11']['kind']" image
