# The service, the command line, the server and the web helper

## apps / reiwandd

### `apps/reiwandd/src/accounts/sending.rs`

- `pub(super) const STALLED: (Duration, Duration) = (Duration::from_secs(`: How long an upload may hand nothing to the connection, and wait for the answer once all of it is sent, before the network counts as gone: the server answers a whole file within seconds.
- `pub(super) fn stoppable<T>(`: Runs one request of an upload until it ends or `stop` is set (the job was cancelled), so Cancel stops it at once instead of after the request's own limit.
- `pub(super) fn watched<T>(`: Waits for the upload of `size` bytes counted in `sent`, telling `progress` how far it is, and fails when nothing moves for `limits.0` while sending, or `limits.1` once all is sent: a network that went silent keeps the connection open.
- `pub(super) fn sent_by<T>(`: `watched` for a job: its Cancel and its progress.
- `type Abandoned = BTreeMap<String, BTreeSet<String>>;`: The uploads this computer opened and could not give back (the server was unreachable), by the server's address, kept in `uploads-abandoned.json` of the daemon's data so a restart keeps them.
- `fn readable(file: &Path) -> bool {`: A file of another format, or damaged, is left as it is and not used, like the other data files.
- `matches!(gone, Ok(Ok(_))) || matches!(gone, Ok(Err(reiwand_account::Er`: a server that no longer has it (expired, finished elsewhere) is as good as given back
- `pub(super) fn abandon(api: &reiwand_account::Api, id: &str, file: Path`: Gives back the upload a failed or cancelled job had opened, so it holds neither one of the two open uploads the server allows nor its bytes of the quota. It runs aside so the job ends at once; without a network it is kept in `file` and tried again before the next upload to that server.
- `pub(super) fn retry_abandoned(api: &reiwand_account::Api, file: &Path)`: Before a new upload: gives back the uploads abandoned on this server while it was unreachable.

### `apps/reiwandd/src/apply.rs`

- `if shown.is_empty() {`: a preview (a library card) keeps no record of use: the library did not change, so it announces nothing

### `apps/reiwandd/src/callers.rs`

- `pub(crate) async fn gives(bus: &zbus::Connection, header: &Header<'_>)`: Who may give and decide permissions. Outside the Flatpak, a trusted caller. Inside it the service cannot tell its callers apart (it sees no process outside its sandbox), so every caller may, as the app, the tray and reiwand-ctl do outside it: the user gives permissions from Reiwand the same way.

### `apps/reiwandd/src/carry/apply.rs`

- `match self.add_repo(&repo.address, "") {`: The fingerprint in the file is never trusted here: a certificate this computer does not trust leaves the repository pending until the user confirms it, as adding it by hand.

### `apps/reiwandd/src/compositor/decoders.rs`

- `pub(super) const MAX_DECODERS: usize = 16;`: Video decoders that may run at once on the whole desktop.
- `pub(super) enum Source {`: Where the frames of a video come from: a decoder of its own, the decoder of another video that plays the same file in step, or a still frame when every decoder is taken.
- `pub(super) struct Wish<'a> {`: What a video wants from its decoder: two videos with the same wish show the same frames.
- `pub(super) fn plan(wishes: &[Wish]) -> HashMap<Reel, Source> {`: Gives every video a source: those that decode keep their decoder, a video in step with one that decodes follows it, and the rest decode until `MAX_DECODERS` run; any further ones show a still.
- `fn stills() -> &'static Mutex<mpsc::Sender<Job>> {`: One thread decodes the still frames, one after another, so stills never add decoders.

### `apps/reiwandd/src/compositor/frames/unseen.rs`

- Module: A screen that is shown and not covered but whose stream does not play stays black on the desktop: the consumer (the Plasma wallpaper) stopped reading it. After a while that is said once in the log, with the state PipeWire gives the stream, so a black wallpaper leaves a trace.
- `pub(super) fn follow(output: &mut Output, streaming: bool, now: Instan`: Follows one output: `Some(since)` the first time it is due to be said, once.

### `apps/reiwandd/src/compositor/status.rs`

- `let problems = |all: &std::collections::BTreeMap<String, OutputStatus>`: an output that appears or goes away without problems changes none: a library card that starts its preview must not make the library load again

### `apps/reiwandd/src/confirm.rs`

- `const LATE: Duration = Duration::from_millis(300);`: How long a close waits for the answer of the same click.
- `let answer = async {`: Plasma sends ActionInvoked and NotificationClosed for the same click almost together: the answer is read first, and a close still waits a moment for an answer that comes after it.

### `apps/reiwandd/src/confirm/settle.rs`

- `fn rests(answer: &zbus::Result<Option<bool>>) -> bool {`: Whether the question goes quiet for a while: after anything but an allow. A question the desktop refused to show (too many notifications at once) waits too, instead of being asked again at once.

### `apps/reiwandd/src/drafts/media.rs`

- `pub(crate) fn listening(document: &str) -> (String, bool) {`: A preview is silent unless its document asks `preview.listen`.

### `apps/reiwandd/src/drafts/pack.rs`

- `fn in_folder(dir: &Path, path: &str) -> Result<PathBuf> {`: A file of the folder by its package path, never one outside it.
- `pub(super) fn draft_scene(dir: &Path, doc: &Value, manifest: &Manifest`: The scene of a draft with the package's own effects, transitions and models, read from the folder as an installed package reads them: without them the preview would leave out every imported effect and say nothing.

### `apps/reiwandd/src/error.rs`

- `Message::error(call, name).build(&(message.replace('\0', "\u{2400}"),)`: A D-Bus string may not hold NUL: the bus would drop the daemon for sending one (a text of a broken file can carry it), so it is shown as its picture instead.

### `apps/reiwandd/src/flatpak.rs`

- `fn status(text: &str) -> String {`: The portal takes a status of at most 96 characters; a longer translation is cut at a character.
- `pub fn commit() -> Option<String> {`: The commit of the Flatpak deployment this process runs from (`app-commit` in `/.flatpak-info`).
- `async fn ask(connection: &zbus::Connection) {`: Asks the Background portal to let the service run with no window, and sets the line the desktop shows for it.
- `let said = status(&crate::words::background_status());`: What the desktop's list of background apps says about the service (portal version 2 and later; an older portal leaves the line empty).
- `assert_eq!(seen.get("reason"), Some(&crate::words::background_reason()`: in the language of the desktop, whichever it is

### `apps/reiwandd/src/hearing.rs`

- `pub(crate) fn silent(output: &str, draft: Option<bool>) -> bool {`: The stream of a preview shows a draft and stays silent until the draft asks to be heard; a screen that shows a draft keeps its sound.

### `apps/reiwandd/src/lockscreen.rs`

- `pub fn show_desktop_on_lock(&self, output: &str) -> Result<()> {`: One screen shows its desktop while locked even when every lock screen has a choice.

### `apps/reiwandd/src/pool.rs`

- `if cfg!(test) {`: Under `cargo test` this is the test runner, which knows no `--worker`: retry later.

### `apps/reiwandd/src/repos/adding.rs`

- `fn offline(site: &str, e: &reiwand_format::Error, after: &str) -> Opti`: A repository that cannot be reached says which host and what the network answered, not only the HTTP library's "error sending request"; `after` says what was kept.

### `apps/reiwandd/src/rotation.rs`

- `pub preset: Option<(String, crate::sceneprops::Stored)>,`: A preset's turn: the package id of its base and the preset's values for it.

### `apps/reiwandd/src/rotation/preset.rs`

- `pub(super) fn through_preset(`: A preset's turn in a playlist shows its base with the preset's values for that turn, as applying the preset does, without writing them as the settings of the base. The same item keeps the turn it had, with any setting tuned during it.
- `pub fn preset_turn(&self, output: &str) -> Option<&(String, Stored)> {`: The preset whose turn it is on an output: the package id of its base and its values.
- `pub fn scene_values(&self, output: &str, package: &str) -> Vec<&Stored`: The stored settings of a package on an output, first wins: a preset's turn, then the output's own settings, then the shared ones.

### `apps/reiwandd/src/scenes.rs`

- `pub wall_shift: Option<f64>,`: For a preview at a chosen time of day: seconds to add to the wall clock so the scene sees that hour when it starts, then runs on from it.

### `apps/reiwandd/src/scenevalues.rs`

- `pub fn store_values(&self, output: &str, props: &Props, change: impl F`: Changes the settings of a package on an output; during a preset's turn in a playlist, the change is made to that turn's values.
- `pub fn write_values(&self, output: &str, props: &Props, change: impl F`: Writes the settings of a package on an output into the configuration.

### `apps/reiwandd/src/spec.rs`

- `let sections: Vec<&str> =`: An interface may span several pages of the specification, each a section of its own.

### `apps/reiwandd/src/sync/download.rs`

- `async fn until<T>(`: Runs one fetch until it ends, the sync is cancelled (`None`) or it takes longer than any file should; the provider's own limits only bound each read, so a server that drips bytes kept a sync and its cancel waiting.

### `apps/reiwandd/src/variants.rs`

- `pub(crate) fn preset_package(&self, path: &Path) -> Result<(Item, Arc<`: The base a preset package is applied through, and the preset's values for it, with the files of the preset taken out into the cache as the chosen files of their settings.

### `apps/reiwandd/src/words.rs`

- `pub fn background_status() -> String {`: The line Plasma (or another desktop) shows for the service in its list of apps running in the background, at most 96 characters (the Background portal's limit).

## apps / reiwand-ctl

### `apps/reiwand-ctl/src/benching.rs`

- `pub(crate) struct Packaged(pub PathBuf, bool);`: The package a bench reads: the file given, or a project folder built into a package that goes when dropped, as `scene render` takes folders too.

### `apps/reiwand-ctl/src/consent.rs`

- `pub fn agreed(answer: &str) -> bool {`: A yes to a `[y/N]` question, also in the languages whose prompt says `[s/N]`.

### `apps/reiwand-ctl/src/updating.rs`

- `fn stored() -> Result<Config> {`: Read from the configuration file, so the updater can ask without the service running.

### `apps/reiwand-ctl/src/webframes.rs`

- Module: The web helper seen from `scene render`: what it says, and the frames of a page on a frame clock.
- `pub fn pump(&mut self, until: Instant, stepped: bool) -> Result<Option`: Takes what the helper says until `until`; returns the last frame, or at once `Stepped` when `stepped`.
- `pub fn frame(&mut self, at: f64, pointer: Option<(f64, f64)>) -> Resul`: Moves the page to `at` seconds and draws it once that time is painted.

### `apps/reiwand-ctl/src/webrender.rs`

- Module: `scene render` of a web package: the page runs in the web helper on a frame clock and each frame is drawn at its own time, without a window.
- `pub fn package(path: &Path) -> Result<Option<PathBuf>> {`: The web package at `path`: a built package or a folder with the manifest of one; `None` for anything else.
- `pub fn run(dir: &Path, wpak: &Path, asked: &Asked, unused: [bool; 6])`: `scene render` of the web package `wpak` found at `dir`, with the options in `unused` given or not.

### `apps/reiwand-ctl/tests/scene/docs.rs`

- `fn pages(prefix: &str) -> Vec<(String, String)> {`: The pages of docs/authoring whose name starts with `prefix`: each page and, since the long pages were split, the pages in the folder of the same name, named by their path from there.
- `pub fn whole(page: &str) -> String {`: A page with the pages of its folder after it, as one text (`docs/<page>` and `docs/<page stem>/`).
- `fn headed(text: &str, name: &str) -> bool {`: An entry of the reference: a heading of any level (the split pages raised some) with the name alone.

## apps / reiwand-server

### `apps/reiwand-server/src/entry.rs`

A signed-in account sent to a page its role does not open: it stays signed in and is told so.

### `apps/reiwand-server/src/frame.rs`

Names the wallpaper of the band under the title; only the front page does.

### `apps/reiwand-server/src/invitation.rs`

The state of the invitation in a sign-up link, read before the form is shown. What is wrong with the invitation of a sign-up link, said before anyone fills the form.

### `apps/reiwand-server/src/naming/mod.rs`

The words a reader sees for a wallpaper: its title and description in the reader's language, and its tags and facets as words instead of ids. `Found` says where a package file is: published in its repository, held for review, or just uploaded. `said` gives the title and description of a package file in the reader's language, read once per file. `localize` puts them on an item when its manifest has them; the stored ones stay when the file cannot be read. The item names its package `id` or `package`, and carries `sha256`, `repo` and `version`. The tags of a package as words; a tag Reiwand has no word for stays as the author wrote it. The facets of a package as words.

### `apps/reiwand-server/src/naming/tables.rs`

The words for the tags Reiwand knows and for the facets the server derives.

### `apps/reiwand-server/src/people/view.rs`

`People::space` is a space the server refused: the account, what was typed and why; the row of that account opens with the typed value and the reason under its field.

### `apps/reiwand-server/src/repos.rs`

`Repos::shown` is the name people see for a repository: its title, or its id when it has none.

### `apps/reiwand-server/src/result/words.rs`

A server answer said in the reader's words: the headline of a status, the reason of a refusal under its field, and why an upload could not be read. `in_words` is a refusal said in the reader's words, for a form that shows it under its field.

### `apps/reiwand-server/src/signup.rs`

Sign-up: the form, the state of its invitation and what was typed after a refusal. `register_form` shows the sign-up form with what was typed and the reason under its field after a refusal.

### `apps/reiwand-server/src/package_page.rs`

When the wallpaper has no published version left because the moderators or its author took it away, the moment they did.

### `apps/reiwand-server/src/account.rs`

- `let failing = format!("{account}\n{}", client.key());`: Failures count per account and client: guessing from elsewhere cannot lock the owner out.

### `apps/reiwand-server/src/health/facts.rs`

- `let free = if cfg!(test) { total / 2 } else { found.f_bavail * unit };`: Under test the row must not depend on how full the disk of the machine is.

### `apps/reiwand-server/src/legal.rs`

- `crate::access::read(&app, &repo, auth.as_ref()).await?;`: A notice about a repository the sender may not read says nothing about its packages.

### `apps/reiwand-server/src/session_copy.rs`

- `let expires: Option<i64> = match source {`: A copy never outlives a year nor the token it was made from (a device token has no end).

### `apps/reiwand-server/src/upload.rs`

- `let open = "SELECT COUNT(*) FROM uploads WHERE user_id = ?1 AND state`: An upload still being received or checked counts as open, and its bytes as used.

### `apps/reiwand-server/tests/private.rs`

- `for package in [DAWN, "org.example.none"] {`: A legal notice about the private repository tells a stranger nothing about its packages.

## apps / reiwand-web

### `apps/reiwand-web/src/clock.rs`

- Module: The frame clock of a rendered page (`Start::clock`): the page's time stands still until the host steps it.
- `pub fn script(post: &str, key: &str, wall: f64) -> String {`: The script that puts the frame clock in the page, before any script of the page runs; `wall` is the wall clock at the first frame in milliseconds.
- `pub fn step(key: &str, at: f64) -> String {`: The call that moves the clock of the page to `at` seconds and paints it.

### `apps/reiwand-web/src/lib.rs`

- `pub clock: Option<f64>,`: Renders the page on a frame clock: its time stands still from this wall clock (seconds since 1970) until `ToWeb::Step { at }` moves it to `at` seconds, and `FromWeb::Stepped` follows once the page painted that time. `None` for a wallpaper, which runs on the real clock.

### `apps/reiwand-web/src/main.rs`

- `const RENDER: &str = " --ignore-gpu-blocklist --disable-gpu-compositin`: WebGL on software GL for a page drawn by `scene render` (`Start::clock` without a render node), which the engine otherwise refuses; a wallpaper never gets it.

### `apps/reiwand-web/src/qt.rs`

- `pub fn open(view: u32, size: (u32, u32), scale: f64) -> bool {`: Whether the view could be made; when it could not, the helper has said why (`host::last`).

### `apps/reiwand-web/src/script.rs`

- `fn frames(mask_gpu: bool) -> String {`: The protections of every frame, applied to the frame itself and, at once, to each frame it inserts or reaches.

### `apps/reiwand-web/src/spawn.rs`

- `pub const NO_BUS: (&str, &str) = ("DBUS_SESSION_BUS_ADDRESS", "unix:pa`: The helper never reaches a message bus: the page's engine needs none, and a fault in it must not let a wallpaper talk to the service or take the app's name. With the address set to a path that is no socket, neither GDBus nor libdbus connects or falls back to `$XDG_RUNTIME_DIR/bus`. (The engine does not start with GDBus's `disabled:`.)
- `cmd.args(["--", "env"]);`: systemd-run itself needs the bus to make the scope; only the helper goes without it.

### `apps/reiwand-web/src/state.rs`

- `pub fn say(link: &Link, message: &FromWeb, fds: &[std::os::fd::Borrowe`: Whether the message reached the daemon.

### `apps/reiwand-web/tests/native.rs`

- Module: C++ of the helper that can be checked without a GPU or Qt, built with AddressSanitizer.

### `apps/reiwand-web/tests/nobus.rs`

- `const FAKE: &str = "#!/bin/sh\nwhile [ \"$1\" != -- ]; do shift; done\`: A fake systemd-run that drops its own options and runs the command after `--`.

### `apps/reiwand-web/tests/page/clock.rs`

- `fn next(page: &mut Page, ring: &mut Option<std::fs::File>, until: Inst`: Waits for the next frame of the page (`None` when none came by `until`), and for `Stepped` when asked.
- `fn steps(script: &str, wanted: &[(f64, [i32; 3])]) -> Page {`: Steps a page drawn without a render node and checks the colour it shows at each time.

### `apps/reiwand-web/tests/page/frames.rs`

- `const LOOK: &str = "const native = (f) => typeof f === 'function' && S`: What a window shows of the things the page must not have: `true` where it is still the engine's own.

### `apps/reiwand-web/tests/page/helper.rs`

- `pub fn wait_for(&mut self, name: &str, fields: &Value, seconds: u64) -`: Waits until a message `name` from the page carries every field of `fields` with its value: the page may report only what changed or all its values at once, as it loaded or not yet.
- `pub fn renderers(helper: u32) -> Vec<u32> {`: The renderers of the helper: Chromium forks them from a zygote, so they are the zygote children (titled as a zygote or retitled as a renderer) whose parent is a zygote and that have no children.
- `let kind = |p: u32, kind: &[u8]| {`: The engine retitles its processes when it has room, writing the title as one string, so the kind is looked for anywhere in the command line, not as a separate argument.

### `apps/reiwand-web/tests/page/isolation.rs`

- `fn languages_seen(languages: Vec<String>) -> Option<serde_json::Value>`: The language that the page, an inner frame and a worker see through `Intl`, `toLocaleString` and `navigator`.
