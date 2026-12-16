# Android, integrations, packaging and scripts

## android

### `android/app/src/main/kotlin/AppInstall.kt`

- `class AppCheck(context: Context, params: WorkerParameters) : Worker(co`: The daily check of the Android app's own releases, while the automatic switch in About is on.
- `object AppInstall {`: Hands the checked APK to the system installer, which asks the person before replacing the app.
- `fun opened(context: Context, intent: Intent?) {`: Called by Main for every intent it gets: only the notification's own action installs.
- `class Installed : BroadcastReceiver() {`: The installer's answer: the system's confirmation to show, or why it did not install.

### `android/app/src/main/kotlin/AppUpdate.kt`

- `fun newerRelease(installed: String?, tag: String): Boolean {`: The release tag `vX.Y.Z` is newer than the installed version name (build data after `+` ignored).
- `fun sameRelease(name: String?, tag: String): Boolean =`: The version name is the release of that tag (build data after `+` ignored).
- `fun apkFor(abis: List<String>): String = when (val abi = abis.firstOrN`: The APK of the release made for the first ABI of the device that has one of its own.
- `fun listedSum(sums: String, name: String): String? =`: The checksum that SHA256SUMS lists for exactly that file name, if any.
- `fun ready(context: Context): String? {`: The version downloaded and checked earlier, while it is still newer than the installed one.
- `fun check(context: Context): Found {`: Looks for a newer release and, if there is one, downloads its APK and checks it. Blocking.
- `private fun sameSigner(context: Context, archive: PackageInfo): Boolea`: The download is signed with the very certificates of the installed app (Android refuses anything else).

### `android/app/src/main/kotlin/Page.kt`

- `blockNetworkLoads = !spec.getBoolean("network") || !Net.open() || !Rea`: Without a proxy override WebSocket and WebRTC would skip the request filter: no network then.
- `if (WebViewFeature.isFeatureSupported(WebViewFeature.WEB_MESSAGE_LISTE`: Only the package's own frames talk to the app: frames of other origins do not get the bridge.

### `android/app/src/main/kotlin/Playlists.kt`

- `fun intervalMinutes(interval: String): Int? {`: The minutes of a stored interval such as "45m", "1h30m" or "2d", or null when it is not one.
- `fun intervalParts(minutes: Int): List<Pair<String, Int>> =`: Days, hours and minutes of an interval, largest first, each with its count.

### `android/app/src/main/kotlin/Plugins.kt`

- `data class Said(@StringRes val id: Int, val args: List<String> = empty`: One line of what a plugin's consent says, as a string and its arguments.
- `fun consent(version: String, license: String, hosts: List<String>, ins`: What the phone tells before a plugin is installed or updated: the same facts as the desktop's consent.
- `fun Plugins(main: Main, changes: Int, run: Run) {`: The installed provider plugins, how to install one from a zip file and how to remove one.
- `internal fun PluginRows(plugins: JSONArray, install: () -> Unit, open:`: The installed plugins with what uses each, and the button that installs one (no state of its own).

### `android/app/src/main/kotlin/ProviderWords.kt`

- `fun kindName(kind: String, described: JSONObject?) =`: The name of a kind of source: the phone's own words, or the title a provider plugin gives.
- `fun fieldLabel(field: JSONObject): String {`: The label of a setting: a provider plugin's own label, else the phone's words for its key.

### `android/app/src/main/kotlin/Reach.kt`

- `val enforced get() = WebViewFeature.isFeatureSupported(WebViewFeature.`: Whether the declared sites can be enforced; without it pages run without network.

### `android/app/src/main/kotlin/Roots.kt`

- `fun saveUserRoots(file: File) {`: The native side trusts only its built-in roots, so it reads the certificate authorities that the user installed (a home server with its own CA) from this file, each after its length.

### `android/app/src/main/kotlin/Words.kt`

- `fun sentence(message: String): String = message.lineSequence().first()`: A daemon message in the app's wording: its first line, starting with a capital letter.

### `android/app/src/test/kotlin/PhoneShots.kt`

- `class PhoneShots {`: Phone screens drawn on the JVM, for captures without an emulator: `./gradlew -p android testDebugUnitTest --tests '*PhoneShots*' -Pshots=DIR -x :app:cargo`. Without `-Pshots` the tests are skipped.
- `compose.mainClock.autoAdvance = false`: A text field's cursor blinks for ever: the clock is moved by hand instead of waiting for idle.
- `compose.onNode(isDialog()).captureRoboImage("$dir/plugins-source.png")`: Under Robolectric a text field never lets the main loop go idle, so this form is drawn with choices and switches only, and its dialog on its own.

## integrations

### `integrations/plasma-tray/contents/ui/Daemon.qml`

- `property string loaded: ""`: The version of the tray Plasma loaded, and whether the service runs another one: after an update the tray keeps its old code until Plasma starts again. A build of one's own ("-local") is not compared. "Later" hides the notice until Plasma starts again.
- `property string installed: ""`: The Flatpak version installed on the host (empty without one): after `flatpak update` the service and this tray both run the old one, so only this tells a newer one is ready.
- `function restartPlasma() {`: Plasma starts again with its user service, which loads the new tray. When the service runs from the Flatpak, Plasma's copies of the wallpaper plugin and tray are what is old, and only the host can refresh them (the Flatpak cannot write `~/.local/share/plasma`): the probe runs `reiwand-plasma | sh` and then restarts Plasma.

### `integrations/plasma-tray/contents/ui/FlatpakProbe.qml`

- `P5Support.DataSource {`: Runs the host commands of flatpak.js. Loaded through a Loader, so a Plasma without this module keeps the rest of the tray.

### `integrations/plasma-tray/contents/ui/Head.qml`

- `Layout.preferredWidth: Math.max(pauseProbe.implicitWidth, resumeProbe.`: As wide as the longer of its two labels, so the volume beside it stays put on a pause.
- `Binding on value {`: While it is held, or what it sent is still on its way back, a state that comes in does not move it under the pointer.

### `integrations/plasma-tray/contents/ui/Updated.qml`

- `ColumnLayout {`: After an update the tray keeps running the code Plasma loaded when it started: this says so, once, and offers to start Plasma again so the new tray loads. With the Flatpak, after `flatpak update` the service runs the old version too: it offers one restart that also refreshes Plasma's copies. When only the copies are old, the notice says so for the Flatpak, since logging out does not refresh them.

### `integrations/plasma-tray/contents/ui/main.qml`

- `Timer {`: A `flatpak update` runs on its own (Discover, a timer): look again now and then.

### `integrations/plasma-wallpaper/contents/ui/Coverage.qml`

- `readonly property bool lockScreen: Qt.application.name === "kscreenloc`: The lock screen is drawn above every window, so the windows under it never cover its wallpaper.

### `integrations/plasma-wallpaper/contents/ui/Lock.qml`

- `readonly property bool own: mine ? !mine.desktop : !!chosen.every`: a screen marked to keep its desktop shows the desktop's own stream

### `integrations/plasma-wallpaper/contents/ui/Stream.qml`

- `if (owned === target)`: The stream of the screen this wallpaper showed before goes back only now that the new one is here: when Plasma swaps the desktops of two screens, the other wallpaper asks for it first and the stream stays open instead of closing and starting again.
- `function reconnect() {`: Connects again to the stream already given, as when the service announces it changed.

### `integrations/plasma-wallpaper/contents/ui/StreamWait.qml`

- `Timer {`: A stream that gives no picture leaves the wallpaper black for good: when the wallpaper is shown and uncovered and its stream gives no picture for a while, connect to it again once, then ask the service for a new stream, and say so in the log (plasmashell's journal). While covered the service draws nothing, so the wait only counts while the wallpaper can be seen.

### `integrations/plasma-wallpaper/contents/ui/config.qml`

- `property var configDialog`: Plasma hands every wallpaper's settings page these two; this one keeps no settings of its own.

## packaging

### `packaging/appimage/integrate.sh`

- `[ -e "$UNIT_DIR/reiwand-update.timer" ] || first_update=1`: The check is on from the first install; one switched off stays off across upgrades.

### `packaging/appimage/update.sh`

- `set -euo pipefail`: reiwand --update [--check | --auto]: looks for a newer release on GitHub, checks the signature of its SHA256SUMS with the release key carried in this AppImage and the AppImage's checksum against it, and installs that version over this one. Never installs an older or equal version. With private mode on it contacts nothing (`reiwand-ctl update allowed` reads the configuration). --check only says whether a newer version exists --auto what the daily timer runs: nothing while its setting is off (`reiwand-ctl update auto off`), and waits while on battery or on a metered connection
- `[ "$MODE" = auto ] || fail "${why#Error: }"`: The timer ends quietly when stopped on purpose (private mode or the setting); asked by hand, it fails.
- `sed '1,/^$/d; /^=/d; /^-----END/d' "$HERE/release-key.asc" | base64 -d`: gpgv reads only binary keyrings: the carried key is armored, so take its base64 body.
- `got=$(APPIMAGE_EXTRACT_AND_RUN=1 "$T/$FILE" --version)`: Extracting instead of mounting: no FUSE needed, also from the timer.
- `if command -v kpackagetool6 >/dev/null 2>&1 && pgrep -u "$(id -u)" -x`: Plasma keeps the tray icon and the wallpaper plugin it already loaded until it starts again.

## scripts

### `scripts/apk-signer.sh`

- `set -euo pipefail`: Verifies the signature of an APK and, with CERT_SHA256 (the SHA-256 of the release certificate, hex with or without colons), that its signer is that certificate. With REQUIRE_CERT=true a missing CERT_SHA256 is an error: a published APK is always checked against the release certificate. [CERT_SHA256=<sha256>] [REQUIRE_CERT=true] ANDROID_HOME=<sdk> scripts/apk-signer.sh <apk>
- `mapfile -t found < <(sed -n 's/^.*[Ss]igner[^:]*:\? certificate SHA-25`: "Signer #1 certificate …" or, per scheme, "V3.0 Signer: certificate …": one certificate in all.

### `scripts/ci-apt.sh`

- `try() {`: a mirror that trickles never trips apt's own timeouts, so each call gets its own limit (90 s for `apt-get update`, 240 s for `apt-get install`, `CI_APT_BRIEF` and `CI_APT_PATIENCE`) and three tries; a call cut while dpkg was configuring leaves it half done, so dpkg finishes that before the next try
- `elsewhere() {`: the next try must not go back to the mirror that trickled: with the runner's mirror list (`/etc/apt/apt-mirrors.txt`, `CI_APT_MIRRORS`) its first mirror is dropped; with plain sources a regional `*.archive.ubuntu.com` becomes `archive.ubuntu.com`. On 1 December 2026 the EC2 mirror served `libclang-18-dev` (28.8 MB) in eight minutes, and Clippy and a test shard ran out of their 20 minutes installing packages
- `.github/actions/apt`: the *Checks* jobs install through this action, which restores the downloads master saved (`apt-<job>-<hash of the packages>`, a pull request can read the caches of master) and saves them only on master; the step stops at 14 minutes so a job names it when it gives up

### `scripts/ci-cache-drop.py`

- `def main(prefix):`: deletes the caches of this branch whose key starts with <prefix>. The Flatpak jobs run it on master right before saving their builder state (1.4 to 2.7 GB per architecture), so only one generation of it ever sits in the 10 GB the repository gets and master's other caches are not evicted. A failure only warns. GH_TOKEN=<token> scripts/ci-cache-drop.py <key-prefix>
- `scripts/ci-cache-clean.sh`: besides older generations and caches idle for six days, it deletes every `flatpak-` cache of a branch other than master; branches only restore master's builder state and never save their own.

### `scripts/discard.sh`

- `discard() {`: discard DIR...: removes the folders a test made for itself. A folder that still has something mounted in it stays where it is, and the removal never crosses into another file system.

### `scripts/docs-site.sh`

- `set -euo pipefail`: Builds the documentation website from docs/ into <out-dir> (needs python3 and pandoc); the work is in scripts/docs-site.py, the template, styles, search and link filter in packaging/docs/. scripts/docs-site.sh <out-dir>

### `scripts/flatpak-repo.sh`

- `set -euo pipefail`: Adds the application commits of the release's Flatpak build repositories (flatpak-repo-<arch>.tar, the same commits a bundle carries) to the signed Flatpak repository published on GitHub Pages and writes the bundles again so that a bundle installed by hand also updates from that repository with `flatpak update`. Each architecture keeps only its newest commit plus a static delta from the previous one (a bundle is about 140 MB and Pages serves at most 1 GB); older installations pull the objects one by one. FLATPAK_GPG_PRIVATE_KEY=<armored key> PAGES_URL=https://<owner>.github.io/<repo> \ scripts/flatpak-repo.sh <build-repos-dir> <pages-dir> <out-dir> The repository lands in <pages-dir>/flatpak/repo, next to reiwand.flatpakrepo and io.github.reiwand.Reiwand.flatpakref; nothing else in <pages-dir> is touched.
- `MAX_SITE_MB=${MAX_SITE_MB:-900} MAX_FILE_MB=95`: Pages serves at most 1 GB and git refuses files over 100 MB.
- `mkdir -p "$REPO"/{extensions,objects,state,tmp/cache,refs/heads,refs/m`: Git keeps no empty folders, and OSTree fails without these in a repository checked out from Pages.
- `for pair in "${BUNDLES[@]}"; do`: The bundles keep the branch the builder gave them; existing installations follow that branch.

### `scripts/flatpak-bundles.sh`

- `set -euo pipefail`: Makes the plain Flatpak bundles (reiwand.flatpak, reiwand-aarch64.flatpak) from the build repositories flatpak-repo-<arch>.tar in <dir>, both at once, with the arguments the flatpak-builder action used; the release attaches them when the repository on Pages could not be updated. scripts/flatpak-bundles.sh <dir>

### `scripts/integration-library.sh`

- `sleep 1`: a library card shows a wallpaper without recording its use, so the library announces no change (the open library would load again and lose its place); the notices of the confirmation above go out first

### `scripts/integration-test.sh`

- `bash "$(dirname "$0")"/integration-carry.sh "$BIN"`: export and import run two daemons of their own, so they go as a separate script

### `scripts/integration-video.sh`

- `if [ -S "$XDG_RUNTIME_DIR/pulse/native" ] && gst-inspect-1.0 pulsesink`: the sound goes straight to PipeWire through a plugin from 1.2, or through the PulseAudio interface when it runs
- `$pulse || wait_for 10 grep -q "no audio output" "$WORK/reiwandd.log" |`: through the PulseAudio interface the server always takes the stream, so only the plugin path reports it

### `scripts/pages-publish.sh`

- `set -euo pipefail`: Keeps the GitHub Pages branch (gh-pages) of the repository as one commit, so the Flatpak objects of older releases do not pile up in its history. scripts/pages-publish.sh fetch <dir> current branch, or an empty one the first time TOKEN=<token> scripts/pages-publish.sh push <dir> <message> GITHUB_REPOSITORY names the repository (owner/name); PAGES_REMOTE replaces its URL in tests.

### `scripts/plasma-image.sh`

- `day=$(sed -n 's/.*:base-\([0-9]\{4\}\)\([0-9]\{2\}\)\([0-9]\{2\}\).*/\`: The packages of the day of the base image (its tag base-YYYYMMDD…), from the Arch archive: the same set every run instead of whatever the mirrors hold that day.

### `scripts/plasma-screens.sh`

- `set -euo pipefail`: A screen that Plasma shows again at another size or scale, then loses, gives its stream back: the plugin releases every claim it took, so the daemon closes the stream of the removed screen. After a daemon restart the plugin asks again without giving back the claim the old daemon held.
- `ready() { grep "stream ready" "$OUT/reiwandd-again.log" | grep -c "$ma`: Plasma may make it the primary one and swap the desktops of the two screens; each wallpaper then asks for its new screen before giving back the old one, so the first screen keeps its stream.

### `scripts/release-finish.sh`

- `set -euo pipefail`: Finishes the draft that scripts/release.sh made: adds the Flatpak bundles to it when they were built, signs SHA256SUMS once (cosign and the release key) and publishes the version. Updaters only see published versions, so none ever finds checksums without their signature or the other way round. VERSION=<semver> scripts/release-finish.sh [<bundles-dir>]
- `own=$(gh api "repos/$GH_REPO/releases" --paginate --jq ".[] | select(.`: What gets signed must be what the release holds: every file of the draft is listed in SHA256SUMS with the SHA-256 that GitHub computed on upload (bundles about to be added are checked above).

### `scripts/release.sh`

- `(cd "$OUT/files" && sha256sum -- * > SHA256SUMS)`: The checksums are signed once, by scripts/release-finish.sh, after the Flatpak bundles join them: until then the version is a draft that no updater sees.

### `scripts/sign-sums.sh`

- `set -euo pipefail`: Writes <SHA256SUMS>.asc, a detached OpenPGP signature made with the release key (the one that also signs the Flatpak repository), which `reiwand --update` checks before installing a new AppImage. FLATPAK_GPG_PRIVATE_KEY=<armored key> scripts/sign-sums.sh <SHA256SUMS>

### `scripts/translations.sh`

- `rusty() {`: xgettext reads Rust as C++: raw strings (r#"…"#), strings over several lines and lifetimes ('a) would look like unterminated literals, so a copy without them is read, at the same paths.

### `scripts/gradle-retry.sh`

- `network=`: runs a Gradle command up to three times, waiting 30 s and then 60 s, but only when its output shows that something could not be downloaded (a plugin "not found in any of the following sources", "Could not resolve/GET/HEAD", a time-out, a reset connection, a 429 or a 5xx answer); any other failure ends at once with its own exit code. On 1 December 2026 the release of 1.3.1 failed with the Kotlin Compose plugin "not found" fourteen seconds into the APK build (`--refresh-dependencies` asks the repositories again even with a warm cache), and the same job passed when run again.
- `untrusted=`: a failed dependency verification is never tried again, even when the same output also says "Could not resolve": it ends at once, so a changed artifact is always seen.

### `android/gradle/verification-metadata.xml`

- `org.jetbrains.kotlin.plugin.compose.gradle.plugin-2.4.21.pom`, `also-trust 2fbd59de…6825`: the plugin marker exists in two forms. Maven Central serves the one JetBrains published (1434 bytes, sha256 `ee66712b…d4f9`, its `.sha1` `491a1a28…3001` agrees); the Gradle plugin portal answers the same path itself with a marker it writes (705 bytes, sha256 `2fbd59de…6825`, last-modified 8 October 2026). Both name `org.jetbrains.kotlin.plugin.compose:org.jetbrains.kotlin.plugin.compose.gradle.plugin:2.4.21` with one dependency, `org.jetbrains.kotlin:compose-compiler-gradle-plugin:2.4.21`; the portal's has no name, licence, developers or scm. Gradle takes the marker from the first repository that answers (`google()`, `mavenCentral()`, `gradlePluginPortal()`); when Maven Central answers 429 (Too Many Requests, as it does to shared runners) Gradle disables it for the build and the portal's marker arrives, which failed verification in the third try of the 1.3.1 release. Checked on 1 December 2026: the plugin itself, `compose-compiler-gradle-plugin-2.4.21-gradle96.jar` (`17b7d35e…395f`) and `.module` (`e7bc61da…f24d`), has its pinned sha256 from Maven Central and from the portal (which redirects to `plugins-artifacts.gradle.org/…/<sha256>/…`). Only the marker gets a second value; the old one stays in case the portal or the build alternate. A build that takes the marker from the portal and keeps the old file fails ("Dependency verification failed"), and passes verification with this file.

### `scripts/wait-artifact.sh`

- `fresh() {`: waits for the artifact that the named job uploads in this run and downloads it into the folder, instead of leaving that to `actions/download-artifact`. The REST list shows an artifact a moment before the artifact service can hand it out: on 1 December 2026 the Fedora job saw the AppImage one second after Package uploaded it and `download-artifact` answered "Artifact not found" three seconds later. A failed download is tried again every 10 s. Only an artifact created after the job started counts, so a run attempted again never takes the one of an earlier attempt; one of a job that was not run again is still found
- `id=$(fresh) || { sleep 15; continue; }`: an empty or broken answer from the API is asked again, not taken as an end

### `scripts/web-engine-test.sh`

- `xvfb-run -a sh -c 'target/debug/web-page --test-threads 1 && scripts/w`: The pages need a display for their GL context; the video test must not see one, or the daemon opens its own X11 surface ("screen") next to the test outputs.
