#!/usr/bin/env bash
set -euo pipefail
declare BIN ROOT WORK daemon_log
crossing=$WORK/crossing
mkdir -p "$crossing"
passage() {
  python3 - "$1" "$ROOT/tests/fixtures/green-64x32.png" "$2" "$3" "$4" <<'PACKAGE'
import json, sys, zipfile
path, preview, way, color, ms = sys.argv[1:]
manifest = {"schema": "reiwand.wpak/1", "id": "org.example." + way, "version": "1.0.0", "title": "Crossing",
            "content": {"rating": "general"}, "photosensitive": False, "origin": {"kind": "original"}, "requires": {"features": ["transition"]},
            "license": "CC0-1.0", "kind": "scene", "entry": "scene.json", "previews": {"thumbnail": "preview.png"}}
passages = {w: {"descriptor": "t/mark.json", "wgsl": "t/mark.wgsl", "duration_ms": int(ms)} for w in way.split("+")}
scene = {"schema": "reiwand.scene/2", "canvas": {"size": [64, 32], "fit": "stretch"},
         "transition": passages, "layers": [{ "id": "blue", "type": "solid", "color": "#0000ff"}]}
mark = {"id": "mark", "stage": "transition", "cost": {"taps": 1, "passes": 1, "scale": 1}}
wgsl = """fn transition(c: Crossing) -> Crossing {
    var o = c;
    o.color = select(after(c.uv), vec4<f32>(%s, 1.0), c.progress < 0.999);
    return o;
}
""" % color
with zipfile.ZipFile(path, "w") as package:
    package.writestr("manifest.json", json.dumps(manifest))
    package.writestr("scene.json", json.dumps(scene))
    package.writestr("t/mark.json", json.dumps(mark))
    package.writestr("t/mark.wgsl", wgsl)
    package.write(preview, "preview.png")
PACKAGE
  complete "$1"
}
imported() {
  local job
  job=$(bus Library1 Import asb 1 "$1" false | out "d[0]")
  wait_for 20 finished "$job" || fail "transition scene import: $(bus Daemon1 GetJob t "$job")"
  reply "r['job']['output']['imported'][0]['uid']" Daemon1 GetJob t "$job"
}
passage "$crossing/own.wpak" in "1.0, 0.0, 1.0" 10000
read -r _ _ _ s31 < <(ctl stream TEST-31 160 90)
"$BIN/probe" "$s31" 600 --hold >/dev/null 2>&1 & hold31=$!
pids+=("$hold31")
ctl set "$ROOT/tests/fixtures/green-64x32.png" -o TEST-31 --fit stretch
shown "$s31" 0 255 0
own=$(imported "$crossing/own.wpak")
ctl lib apply "$own" -o TEST-31
shown "$s31" 255 0 255
expect "s['outputs']['TEST-31']['transition']['plays']" own
timed() { grep -Eq "wallpaper changed: output=TEST-31 item=$1 kind=$2 total_ms=[0-9]+ .* transition_ms=$3 frame_ms=[0-9]+$" "$daemon_log"; }
wait_for 5 timed "[^ ]+" picture "[^ ]+" || fail "a picture did not report the time of its change"
wait_for 5 timed "$own" scene "[0-9]+" || fail "a scene that comes in with its transition did not report the time of its change"
wait_for 20 looks "$s31" 0 0 255 || fail "the scene did not settle after its transition: $("$BIN/probe" "$s31" 3)"
ctl config transition.kind none
ctl set "$ROOT/tests/fixtures/green-64x32.png" -o TEST-31 --fit stretch
shown "$s31" 0 255 0
ctl lib apply "$own" -o TEST-31
expect "s['outputs']['TEST-31']['transition']['why']" chosen
expect "s['outputs']['TEST-31']['transition']['plays']" none
wait_for 5 timed "$own" scene none || fail "a scene shown without a transition did not report the time of its change"
wait_for 20 looks "$s31" 0 0 255 || fail "the transition of a scene played with transitions turned off: $("$BIN/probe" "$s31" 3)"
ctl config transition.kind own
bus Library1 Remove asb 1 "$own" false >/dev/null
echo "a wallpaper with a transition comes in with it"
