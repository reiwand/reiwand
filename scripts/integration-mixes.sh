#!/usr/bin/env bash
set -euo pipefail
declare rot
mix_source=$(ctl lib add "$rot" --wait | sed -n 1p)
read -r red blue green < <(ctl lib search "sort:title source:$mix_source" --json | js "' '.join(i['uid'] for i in r['items'])")
ctl playlist new Mix >/dev/null
ctl playlist add Mix "$red"
[ "$(ctl playlist source add Mix library "uid:$blue")" = 1 ] || fail "the new source is not the second one"
ctl playlist source set Mix 0 --weight 3
listed="[(x['kind'], x['weight'], x['count']) for x in r['playlist']['sources']], r['total']"
[ "$(ctl playlist show Mix --json | js "$listed")" = "([('hand', 3, 1), ('library', 1, 1)], 2)" ] ||
  fail "mixed playlist: $(ctl playlist show Mix --json)"
read -r _ _ _ _ < <(ctl stream TEST-32 160 90)
mixed="s['outputs']['TEST-32']['item']"
ctl playlist start Mix -o TEST-32 && expect "$mixed" "$red"
turns=()
for _ in 1 2 3 4 5 6 7; do ctl next -o TEST-32 && turns+=("$(field "$mixed")"); done
want=("$red" "$blue" "$red" "$red" "$red" "$blue" "$red")
[ "${turns[*]}" = "${want[*]}" ] || fail "the turns do not follow the weights 3 and 1: ${turns[*]}"
ctl prev -o TEST-32 && expect "$mixed" "$blue"
refused() { if ctl playlist "$@" 2>/dev/null; then fail "playlist $* was accepted"; fi; }
refused source add Mix hand
refused source add Mix provider nowhere
refused source add Mix library "uid:$green" --weight 11
refused query Mix "kind:image"
ctl playlist source add Mix folder "$rot" >/dev/null
[ "$(ctl playlist show Mix --json | js "r['playlist']['sources'][2]['count']")" = 3 ] || fail "the folder source"
ctl playlist source move Mix 2 0
ctl playlist source rm Mix 0 && ctl playlist source rm Mix 0
refused add Mix "$green"
refused source rm Mix 0
[ "$(ctl playlist show Mix --json | js "r['playlist']['query']")" = "uid:$blue" ] ||
  fail "a playlist of one search is not that search: $(ctl playlist show Mix --json)"
ctl playlist source add Mix hand >/dev/null && ctl playlist add Mix "$green" "$red"
ctl playlist remove-at Mix 0 2 && ctl playlist insert-at Mix 0 "$red" "$red"
hand() { ctl playlist show Mix --json | js "[x['count'] for x in r['playlist']['sources'] if x['kind'] == 'hand']"; }
[ "$(ctl playlist clear Mix | tr '\n' ' ')" = "$red $red $green " ] || fail "clear does not give the entries back"
[ "$(hand)" = "[0]" ] || fail "clear left entries: $(hand)"
ctl playlist add Mix "$blue"
[ "$(ctl playlist source rm Mix 1 --forget)" = "$blue" ] || fail "rm --forget"
ctl playlist source add Mix hand >/dev/null
[ "$(hand)" = "[0]" ] || fail "forgotten entries came back"
ctl release TEST-32 && ctl playlist rm Mix
ctl lib unsource "$mix_source"
echo "mixed playlist checks passed"
