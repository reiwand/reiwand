#!/usr/bin/env bash
set -euo pipefail
declare site dusk
release() {
  (
    cd "$site"
    rm -rf bump
    cp -r dusk bump
    python3 -c "import json, sys; m = json.load(open(sys.argv[1])); m['version'] = sys.argv[2]
m['inputs'] = m.get('inputs', []) + sys.argv[3:]
json.dump(m, open(sys.argv[1], 'w'))" bump/manifest.json "$@"
    ctl pack build bump -o "dusk-$1.wpak" >/dev/null
    ctl repo add repo "dusk-$1.wpak" >/dev/null
    ctl repo publish repo --key online.key >/dev/null
  )
  ctl remote refresh --wait >/dev/null
}
versions() { ctl pkg ls --json | jq_ "sorted(p['version'] for p in r['packages'])"; }
newest() { [ "$(versions)" = "['$1']" ]; }
first=$(jq_ "r['version']" <"$site/dusk/manifest.json")
IFS=. read -r major minor _ <<<"$first"
second=$major.$((minor + 1)).0 third=$major.$((minor + 1)).1 fourth=$major.$((minor + 2)).0
ctl pkg install "$dusk" --wait >/dev/null
expect "s['options']['repos.auto_update']" False
release "$second"
[ "$(versions)" = "['$first']" ] || fail "a package was updated without the setting: $(versions)"
[ "$(ctl pkg ls --json | jq_ "[p['update'] for p in r['packages']]")" = "['$second']" ] ||
  fail "the update is not listed: $(ctl pkg ls --json)"
ctl config repos.auto_update true
wait_for 20 newest "$second" || fail "the setting did not update the package: $(versions)"
ctl lib apply "$(ctl pkg ls --json | jq_ "r['packages'][0]['item']")" >/dev/null
release "$third"
wait_for 20 newest "$third" || fail "the version shown on a screen was kept after the update: $(versions)"
grep -q "$third.wpak" "$XDG_CONFIG_HOME/reiwand/config.toml" || fail "the screen was not moved to the new version"
release "$fourth" audio
held() { [ "$(ctl pkg ls --json | jq_ "any(p.get('asks') for p in r['packages'])")" = True ]; }
wait_for 20 held || fail "no note for the new permission: $(ctl pkg ls --json)"
[ "$(ctl pkg ls --json | jq_ "[(p['version'], p['update'], p['asks']) for p in r['packages'] if p['update']]")" = \
  "[('$third', '$fourth', ['audio'])]" ] || fail "the held update: $(ctl pkg ls --json)"
ctl pkg ls | grep -q "asks for new permissions (audio)" || fail "the listing does not say what the update asks for"
ctl pkg upgrade >/dev/null
newest "$third" || fail "an update with a new permission was installed by the bulk action: $(versions)"
ctl pkg install "$dusk" --wait >/dev/null
newest "$fourth" || fail "the update asked for by hand was not installed: $(versions)"
ctl config repos.auto_update false
ctl clear >/dev/null
ctl pkg uninstall "$dusk"
echo "update checks passed"
