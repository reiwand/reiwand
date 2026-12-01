# shellcheck shell=bash
declare daemon
cp -r "$ROOT/scenes/dusk" "$WORK/old-dusk"
version() {
  python3 -c 'import json, sys
path = sys.argv[1] + "/manifest.json"
m = json.load(open(path))
m.update(id="org.example.olddusk", version=sys.argv[2])
json.dump(m, open(path, "w"))' "$WORK/old-dusk" "$1"
  ctl pack build "$WORK/old-dusk" -o "$WORK/out/old-dusk-$1.wpak" >/dev/null
}
version 1.22.0 && version 1.23.0
ctl pkg import "$WORK/out/old-dusk-1.22.0.wpak" --wait >/dev/null || fail "importing the scene made before the update"
dusk=$(reply "r['items'][0]['uid']" Library1 Search suu "local:yes" 0 1)
copy=$(reply "r['item']['path']" Library1 GetItem s "$dusk")
ctl lib fav "$dusk" && ctl lib rate 4 "$dusk"
ctl playlist new Kept >/dev/null && ctl playlist add Kept "$dusk"
stop_daemon "$daemon" "$WORK/reiwandd.log"
python3 -c 'import os, sqlite3, sys, zipfile
copy, db, uid = sys.argv[1:]
with zipfile.ZipFile(copy) as z:
    files = {n: z.read(n) for n in z.namelist()}
files["scene.json"] = files["scene.json"].replace(b"reiwand.scene/3", b"reiwand.scene/2", 1)
os.chmod(copy, 0o644)
with zipfile.ZipFile(copy, "w") as z:
    for name, data in files.items():
        z.writestr(name, data)
con = sqlite3.connect(db)
con.execute("UPDATE items SET pkg_id = NULL, pkg_version = NULL, pkg_type = NULL, pkg_read = NULL WHERE uid = ?", (uid,))
con.commit()' "$copy" "$XDG_DATA_HOME/reiwand/library.db" "$dusk"
start_daemon "$WORK/reiwandd.log"
unread() { [ "$(reply "(r['item']['package'] or {}).get('version'), 'reiwand.scene/2' in (r['item']['error'] or '')" Library1 GetItem s "$dusk")" = "('1.22.0', True)" ]; }
wait_for 30 unread || fail "a scene no longer read lost its package: $(ctl lib show "$dusk" --json | head -c 600)"
ctl pkg import "$WORK/out/old-dusk-1.23.0.wpak" --wait >/dev/null || fail "importing the new version of the scene"
[ "$(reply "r['total']" Library1 Search suu "local:yes" 0 0)" = 1 ] || fail "the new version did not replace the entry no longer read: $(ctl lib search local:yes --json | head -c 600)"
kept="[r['item'][k] for k in ('uid', 'error', 'favorite', 'rating')], r['item']['package']['version']"
[ "$(reply "$kept" Library1 GetItem s "$dusk")" = "(['$dusk', None, True, 4], '1.23.0')" ] || fail "the replaced entry: $(ctl lib show "$dusk" --json | head -c 600)"
[ "$(reply "r['items'][0]['uid']" Library1 Search suu "in:Kept" 0 1)" = "$dusk" ] || fail "the replaced entry left its playlist"
bus Library1 Remove asb 1 "$dusk" true >/dev/null
ctl playlist rm Kept >/dev/null
