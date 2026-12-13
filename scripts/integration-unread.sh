# shellcheck shell=bash
declare daemon
cp -r "$ROOT/scenes/dusk" "$WORK/other-dusk"
version() {
  python3 -c 'import json, sys
path = sys.argv[1] + "/manifest.json"
m = json.load(open(path))
m.update(id="org.example." + sys.argv[2], version=sys.argv[3])
json.dump(m, open(path, "w"))' "$WORK/other-dusk" "$1" "$2"
  ctl pack build "$WORK/other-dusk" -o "$WORK/out/$1-$2.wpak" >/dev/null
}
version otherdusk 1.22.0 && version otherdusk 1.23.0 && version otherdawn 1.0.0
ctl pkg import "$WORK/out/otherdusk-1.22.0.wpak" "$WORK/out/otherdawn-1.0.0.wpak" --wait >/dev/null ||
  fail "importing the scenes made before the update"
named() { reply "[i['uid'] for i in r['items'] if i['package']['id'] == 'org.example.$1'][0]" Library1 Search suu "local:yes" 0 2; }
dusk=$(named otherdusk) && dawn=$(named otherdawn)
copy=$(reply "r['item']['path']" Library1 GetItem s "$dawn")
ctl lib fav "$dusk" && ctl lib rate 4 "$dusk"
ctl playlist new Kept >/dev/null && ctl playlist add Kept "$dusk"
stop_daemon "$daemon" "$WORK/reiwandd.log"
python3 -c 'import os, sqlite3, sys, zipfile
con = sqlite3.connect(sys.argv[1])
for uid in sys.argv[2:]:
    (copy,) = con.execute("SELECT path FROM items WHERE uid = ?", (uid,)).fetchone()
    with zipfile.ZipFile(copy) as z:
        files = {n: z.read(n) for n in z.namelist()}
    files["scene.json"] = files["scene.json"].replace(b"reiwand.scene/1", b"reiwand.scene/2", 1)
    os.chmod(copy, 0o644)
    with zipfile.ZipFile(copy, "w") as z:
        for name, data in files.items():
            z.writestr(name, data)
    con.execute("UPDATE items SET pkg_id = NULL, pkg_version = NULL, pkg_type = NULL, pkg_read = NULL WHERE uid = ?", (uid,))
con.commit()' "$XDG_DATA_HOME/reiwand/library.db" "$dusk" "$dawn"
start_daemon "$WORK/reiwandd.log"
unread() { [ "$(reply "(r['item']['package'] or {}).get('version'), 'reiwand.scene/2' in (r['item']['error'] or '')" Library1 GetItem s "$dusk")" = "('1.22.0', True)" ]; }
wait_for 30 unread || fail "a scene no longer read lost its package: $(ctl lib show "$dusk" --json | head -c 600)"
[ "$(reply "r['total']" Library1 Search suu "unread:yes local:yes" 0 0)" = 2 ] || fail "unread:yes does not find the scenes no longer read"
ctl pkg import "$WORK/out/otherdusk-1.23.0.wpak" --wait >/dev/null || fail "importing the new version of the scene"
[ "$(reply "r['total']" Library1 Search suu "local:yes" 0 0)" = 2 ] || fail "the new version did not replace the entry no longer read: $(ctl lib search local:yes --json | head -c 600)"
kept="[r['item'][k] for k in ('uid', 'error', 'favorite', 'rating')], r['item']['package']['version']"
[ "$(reply "$kept" Library1 GetItem s "$dusk")" = "(['$dusk', None, True, 4], '1.23.0')" ] || fail "the replaced entry: $(ctl lib show "$dusk" --json | head -c 600)"
[ "$(reply "r['items'][0]['uid']" Library1 Search suu "in:Kept" 0 1)" = "$dusk" ] || fail "the replaced entry left its playlist"
if ctl lib rm --unread </dev/null >"$WORK/out/unread.out" 2>&1; then fail "lib rm --unread removed without asking"; fi
grep -q "^1 imported wallpaper that this version of Reiwand cannot read:$" "$WORK/out/unread.out" || fail "lib rm --unread does not show what it removes: $(cat "$WORK/out/unread.out")"
grep -q "add --yes to remove it without asking" "$WORK/out/unread.out" || fail "lib rm --unread does not ask: $(cat "$WORK/out/unread.out")"
[ -e "$copy" ] || fail "lib rm --unread deleted a copy without consent"
[ "$(reply "r['total']" Library1 Search suu "local:yes" 0 0)" = 2 ] || fail "lib rm --unread removed without consent"
[ "$(ctl lib rm --unread --yes 2>/dev/null)" = "removed 1 from the library with its copy" ] || fail "lib rm --unread --yes"
[ ! -e "$copy" ] || fail "lib rm --unread kept the copy"
[ "$(reply "r['items'][0]['uid']" Library1 Search suu "local:yes" 0 1)" = "$dusk" ] || fail "lib rm --unread removed the wrong entries"
[ "$(ctl lib rm --unread --yes)" = "no imported wallpaper is left that this version of Reiwand cannot read" ] || fail "lib rm --unread with nothing to remove"
bus Library1 Remove asb 1 "$dusk" true >/dev/null
ctl playlist rm Kept >/dev/null
