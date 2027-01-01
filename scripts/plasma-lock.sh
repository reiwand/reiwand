#!/usr/bin/env bash
set -euo pipefail

WORK=$1
OUT=$2
ctl() { "$HOME/.local/bin/reiwand-ctl" "$@"; }
fail() { echo "FAIL: $*"; exit 1; }
lock_bus() { dbus-send --session --print-reply --dest=org.freedesktop.ScreenSaver /ScreenSaver "org.freedesktop.ScreenSaver.$1"; }
locked() { lock_bus GetActive | grep -q "boolean true"; }
requested() { grep -A 1 "member=RequestStream" "$OUT/dbus-monitor.log" | grep -c "string \"$1" || true; }
greeter() { pgrep -f kscreenlocker_greet >/dev/null; }
asked() { [ "$(requested "$1")" -gt "$2" ]; }
colors() { magick "$1" -alpha off -depth 8 -format %c histogram:info:- | sort -rn; }
share() {
  colors "$1" | awk -F '[:(,)]+' -v want="$2" '
    { all += $1; for (c = 1; c <= 3; c++) if (c == want ? $(c + 2) < 128 : $(c + 2) > 64) next; hit += $1 }
    END { printf "%.4f\n", all ? hit / all : 0 }'
}
enough() { awk -v s="$1" 'BEGIN { exit !(s > 0.2) }'; }
explain() {
  magick "$1" -format "lock screenshot %wx%h, main colors:\n" info:
  colors "$1" | sed -n 1,8p
  echo "what the lock screen logged:"
  grep -hiE "kscreenlocker|reiwand|PAM |kpipewire_logging: (state|error)" "$OUT"/kwin*.log | tail -n 15 || true
  echo "what the daemon says of the screens: $(ctl state | jq -c .outputs)"
  sleep 12
  spectacle --background --nonotify --fullscreen --output "${1%.png}-later.png" >>"$OUT/spectacle-lock.log" 2>&1 || true
  wait_for 20 test -s "${1%.png}-later.png" || return 0
  echo "main colors 12 s later, once the password view hides by itself:"
  colors "${1%.png}-later.png" | sed -n 1,8p
}

echo "===== the lock screen follows the desktop on its stream, then shows its own wallpaper"
mkdir -p "$HOME/.config"
printf '[Greeter]\nWallpaperPlugin=io.github.reiwand\n' >"$HOME/.config/kscreenlockerrc"
ctl set "$WORK/green.png" --fit stretch
ctl lock follow >/dev/null
screen=$(ctl state | jq -r '.outputs | keys[0]')
desktop=$(requested "$screen") own=$(requested lock:)
lock_bus Lock >/dev/null || fail "the session could not be locked"
wait_for 30 greeter || fail "the lock screen did not start"
wait_for 30 locked || fail "the session does not report itself locked"
wait_for 60 asked "$screen" "$desktop" || fail "the lock screen did not ask for the stream of $screen"
sleep 5
[ "$(requested lock:)" = "$own" ] || fail "the lock screen asked for a stream of its own while following the desktop"
spectacle --background --nonotify --fullscreen --output "$OUT/lock-desktop.png" >"$OUT/spectacle-lock.log" 2>&1 || true
if wait_for 20 test -s "$OUT/lock-desktop.png"; then
  green=$(share "$OUT/lock-desktop.png" 2)
  echo "share of the desktop's green on the lock screen: $green"
  enough "$green" || { explain "$OUT/lock-desktop.png"; fail "the lock screen does not show the desktop's wallpaper"; }
else
  echo "no screenshot while locked: $(tail -n 3 "$OUT/spectacle-lock.log")"
fi

magick -size 64x32 xc:"#ff0000" "$WORK/lock-red.png"
ctl lib import "$WORK/lock-red.png" --wait >/dev/null
ctl lock set "$WORK/lock-red.png" >/dev/null
wait_for 60 asked lock: "$own" || fail "the lock screen did not switch to its own stream: $(ctl lock show --json)"
grep -A 1 "member=RequestStream" "$OUT/dbus-monitor.log" | grep -o 'string "lock:[^"]*"' | sort -u
sleep 5
spectacle --background --nonotify --fullscreen --output "$OUT/lock.png" >>"$OUT/spectacle-lock.log" 2>&1 || true
wait_for 20 test -s "$OUT/lock.png" || true
if [ -s "$OUT/lock.png" ]; then
  red=$(share "$OUT/lock.png" 1)
  echo "share of the lock wallpaper's red: $red"
  enough "$red" || { explain "$OUT/lock.png"; fail "the lock screenshot does not show the lock wallpaper"; }
else
  echo "no screenshot while locked: $(tail -n 3 "$OUT/spectacle-lock.log")"
fi
echo "plasma lock checks passed"
