#!/usr/bin/env bash
set -euo pipefail
trap 'echo "FAIL (code $?): $(basename "$0") line $LINENO: $BASH_COMMAND" >&2' ERR
absent() {
  if "$@"; then
    echo "FAIL: $(basename "$0") line ${BASH_LINENO[0]}: this must find nothing: $*" >&2
    exit 1
  fi
}
build=${1:?usage: REIWAND_VERSION=<version> $0 <bundle or build repository>}
version=${REIWAND_VERSION:?}
app=io.github.reiwand.Reiwand
if [ -d "$build" ]; then
  flatpak remote-add --if-not-exists --no-gpg-verify reiwand-build "file://$(cd "$build" && pwd)"
  flatpak install -y --noninteractive reiwand-build $app
else
  flatpak install -y --noninteractive --bundle "$build"
fi
run=(flatpak run --env=QT_QPA_PLATFORM=offscreen --env=TMPDIR=/var/tmp --env=REIWAND_APP_CHECK_SHARDS="${SHARDS:-3}")
for bin in reiwand-ctl reiwandd; do
  said=$("${run[@]}" --command=$bin $app --version)
  echo "$bin --version says: $said"
  test "$said" = "$bin $version"
done
"${run[@]}" --command=reiwand-app $app --check
test -x "$(flatpak info -l $app)/files/bin/reiwand-web"
grep -aq libQt6WebEngineQuick.so "$(flatpak info -l $app)/files/bin/reiwand-web"
flatpak run --command=test $app -x /app/bin/QtWebEngineProcess
files=$(flatpak info -l $app)/files
exports=${files%%/app/*}/exports/share
"${run[@]}" --command=reiwand-plasma $app > plasma.sh
sh -n plasma.sh
for p in wallpapers/io.github.reiwand plasmoids/io.github.reiwand.tray; do
  grep -qF "\"Version\": \"${version%%+*}\"" "$files/share/plasma/$p/metadata.json"
  grep -F -e "--install '$files/share/plasma/$p'" plasma.sh
done
grep -e "^mkdir " -e "^chmod " plasma.sh | sh
test "$(stat -c %a "${XDG_DATA_HOME:-$HOME/.local/share}/reiwand/edits")" = 700
dir=$(mktemp -d "$HOME/.reiwand-check-XXXXXX")
cp "$(dirname "$0")/../../scenes/pond/preview.jpg" "$dir/"
flatpak run --filesystem="$dir:ro" --command=reiwand-ctl $app edit set "$dir/preview.jpg" ev=0.5
grep -l '"ev"' "${XDG_DATA_HOME:-$HOME/.local/share}"/reiwand/edits/*.json
test ! -e "$dir/preview.jpg.reiwand.json"
rm -r "$dir"
test -f "$files/share/reiwand/kwin-pointer/contents/code/main.js"
grep -qF "\"Version\": \"${version%%+*}\"" "$files/share/reiwand/kwin-pointer/metadata.json"
for name in .Daemon:reiwandd :reiwand-app; do
  grep -x "Exec=.* --command=/app/bin/${name#*:} $app" "$exports/dbus-1/services/io.github.reiwand${name%%:*}.service"
done
absent grep -l '^SystemdService=' "$exports"/dbus-1/services/io.github.reiwand*.service
desktop=$exports/applications/$app.desktop
grep -x "Exec=.* --command=/app/bin/reiwand-app --file-forwarding $app @@u %U @@" "$desktop"
grep -x "Icon=$app" "$desktop"
absent grep -q '^DBusActivatable=' "$desktop"
test -f "$exports/icons/hicolor/scalable/apps/$app.svg"
test -f "$exports/icons/hicolor/48x48/apps/$app.png"
grep -qF "content_attribute id=\"sex-nudity\"" "$files/share/metainfo/$app.metainfo.xml"
test -s "$files/share/licenses/$app/THIRD-PARTY-NOTICES"
grep -qF "<release version=\"${version%%+*}\"" "$files/share/metainfo/$app.metainfo.xml"
ls "$files/bin/reiwandd" "$files/bin/reiwand-ctl" "$files/bin/reiwand-app" "$files/bin/reiwand-web"
absent grep -l -E '/run/build|/(home|root)/' "$files"/bin/reiwand*
