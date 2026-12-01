# The libraries

## crates / reiwand-account

### `crates/reiwand-account/src/api.rs`

- `pub async fn put_file_counted(`: `put_file`, adding to `sent` each part of the file as it is handed to the connection.

### `crates/reiwand-account/src/counted.rs`

- `pub(crate) struct Counted<R> {`: A reader that adds what it reads to `sent`, so whoever waits on an upload sees it move, or stall.

## crates / reiwand-android

### `crates/reiwand-android/src/library/emptied.rs`

- `pub(super) fn lists_of(lib: &Library, uids: &[&str]) -> Vec<String> {`: The lists that hold any of these items, before they leave the library.
- `pub(super) fn release(lib: &Library, lists: &[String]) -> Result<(), E`: A list that was left empty stops being the list of any screen, so no screen points at a list that has nothing to show.
- `pub(crate) fn impact(lib: &Library, uid: &str) -> Result<Value, Error>`: What removing an item takes along: whether a screen shows it (on its own or as the only item of its list) and the presets of the library that need it as their base.

### `crates/reiwand-android/src/page/script.rs`

- `const POST: &str = "((h) => (m) => (h.postMessage || h.post).call(h, J`: The app's listener gives `postMessage`; an older WebView gives the interface with `post`.

### `crates/reiwand-android/src/providers.rs`

- `let (known, broken) = match kind(&entry.kind) {`: a source whose plugin no longer opens is still listed, with why, so that it can be removed

### `crates/reiwand-android/src/providers/kinds.rs`

- `pub(super) enum Known {`: A kind of source: one of the phone's own, or one an installed provider plugin adds.

### `crates/reiwand-android/src/providers/plugged.rs`

- `pub(super) fn kinds() -> Vec<Value> {`: The kinds of source the installed plugins add, described like the phone's own kinds, with the plugin's title and the label of each setting.
- `pub(super) fn inspect(path: &str) -> Result<Value, Error> {`: What the consent shows before a plugin is installed: the plugin, what changes against the installed version, and the token that installing must give back.

### `crates/reiwand-android/src/store.rs`

- `pub(crate) fn write_from(`: Writes a file as it comes, so a large video or sound of a package never sits whole in memory.

### `crates/reiwand-android/src/tests/shown.rs`

- `pub(super) fn green_stretched() -> String {`: Stores the green picture and shows it stretched with sound on, as a first wallpaper chosen by hand.

### `crates/reiwand-android/tests/full.rs`

- `let probe = format!("mount -t tmpfs -o size=1m none '{}'", mount.displ`: Some machines forbid a private namespace with its own mounts: there is no small disk to fill.

## crates / reiwand-audio

### `crates/reiwand-audio/src/others.rs`

- `pub type Owner = (&'static str, &'static str);`: The property every sound stream of this process carries, and its value.
- `fn theirs<'a>(value: impl Fn(&str) -> Option<&'a str>, ours: &dyn Fn(u`: Whether a PipeWire node is a sound another application plays: a playback stream that neither carries this process's own mark (`owner`, a property and its value) nor comes from a process `ours` claims. Streams made through PipeWire itself carry no process id, so the mark is what tells ours.
- `let class = global.props.and_then(|p| p.get("media.class"));`: The registry only carries a few properties of a node (its class, not the mark or the process id): which node is whose is read from the node's own info below.
- `if let Some(props) =`: Only an info that says its properties changed carries them.

### `crates/reiwand-audio/tests/others.rs`

- `fn tone() -> PathBuf {`: Two seconds of a quiet tone, as a WAV file pw-cat plays.
- `fn told(rx: &mpsc::Receiver<bool>, wait: Duration) -> bool {`: Whether the watcher says another application plays within `wait`.
- `let Some(mut other) = play(&file, "someone-else") else {`: Another application first: without it heard, this computer cannot play a stream at all.

## crates / reiwand-carry

### `crates/reiwand-carry/src/device.rs`

- `"playback.allow_flashing",`: What each device consents to by itself: a file never turns these on or off.

## crates / reiwand-core

### `crates/reiwand-core/src/message.rs`

- `pub fn install(catalogs: &'static [(&'static str, &'static str)]) {`: The translations of the messages come from the program, not from this crate: reiwandd, the app and reiwand-ctl hand over `reiwand_messages::CATALOGS` first thing in `main`, the phone library before it tells a message in a language, and a test that reads a message in Spanish before it does. Until then every message reads in English. Kept out of this crate so touching po/ does not rebuild every crate above it.

### `crates/reiwand-core/src/loader.rs`

- Module: Serialises the first-time loading of foreign graphics and media libraries. The graphics driver takes its own dispatch lock and then asks the dynamic loader for its lock (it opens another library); a media codec plug-in is opened while the loader holds its lock and then asks for the graphics lock. Two threads doing one each can wait for each other for ever. Every one-time path that may open such a library runs inside [`serialised`], so the two orders never interleave. The lock is taken on one-time paths only, never per frame.
- `pub fn serialised<T>(work: impl FnOnce() -> T) -> T {`: Runs `work` while holding the process-wide loader lock. Calls nested on one thread are fine.

### `crates/reiwand-core/src/lock.rs`

- `pub desktop: Option<bool>,`: Only for one screen: `true` shows its desktop even while every lock screen has a choice. Absent, the screen follows the choice for every screen, as before.

### `crates/reiwand-core/src/model/gpu.rs`

- `pub left_out: Vec<String>,`: The effects the preview leaves out and why, as `outputs[x].left_out` says them.

### `crates/reiwand-core/src/model/plugins.rs`

- `pub step: String,`: `new`, `newer`, `same` or `older` than the installed version.

### `crates/reiwand-core/src/model/state.rs`

- `pub flatpak_commit: Option<String>,`: The deployment of the Flatpak this daemon runs from, null outside one: how the tray knows an installed Flatpak concerns the running service.

### `crates/reiwand-core/src/net.rs`

- `pub struct Updates {`: The daily check for a new version that the AppImage installs (`[updates]`; without the block the check is on). Private mode stops it as well.
- `pub fn auto_updates(&self) -> bool {`: Whether the daily check for a new version is on (private mode stops it apart from this).

## crates / reiwand-dbus-spec

### `crates/reiwand-dbus-spec/build.rs`

- `fn dbus_spec() -> String {`: The D-Bus interfaces as one text, the way docs/specs/dbus.md held them before it was split into pages: "## `io.github.reiwand.X`" for each interface, "### `Member(…)`" for each member, whatever level a page heads them at; a page holds one interface under its title, or several under headings.
- `let mut dirs = vec![PathBuf::from("../../docs/specs/dbus")];`: Builds from a copy without docs/ (the server image, the phone library) get an empty text; only the checks of the source tree read it. Touching a page rebuilds this crate and the three that read the text (reiwandd, the app and the reiwand-ctl tests), not everything above reiwand-core.
- `fn member(text: &str) -> bool {`: A heading of a member: a method "`Name(…)`", a signal "Signal `Name(…)`" or a property "Property `name`".

### `crates/reiwand-dbus-spec/src/lib.rs`

- `pub const SPEC: &str = include_str!(concat!(env!("OUT_DIR"), "/dbus.md`: The interfaces and their members as one text, gathered from the pages of docs/specs/dbus.

## crates / reiwand-depth

### `crates/reiwand-depth/src/fetch.rs`

- `const SLOWEST: u64 = 32 << 10;`: Slowest speed a download may keep, so a stalled one ends; it resumes next time.
- `pub(crate) fn patience(rest: u64) -> Duration {`: Time for a whole request: a minute plus the rest of the file at the slowest speed. One fixed minute cut every model larger than a minute of the line's speed.

### `crates/reiwand-depth/src/install.rs`

- `fn hold(dir: &Path, asset: &Asset) -> Result<File> {`: One download or install of an asset at a time, across the app, the daemon and the command line: they would otherwise write the same partial file.

### `crates/reiwand-depth/src/store.rs`

- `pub fn sized(&self, sha256: &str, depth: &Depth) -> Vec<PathBuf> {`: Maps made for the same picture and model at any input size, so moving the input size keeps showing the last map until a new one is made.

## crates / reiwand-editor

### `crates/reiwand-editor/src/batch.rs`

- `for _ in 0..2 {`: The manifest follows the whole batch at once: a sync per action read the whole scene each time, so a batch of n actions took about n^1.5.
- `crate::scripts::restore(&self.dir, &self.doc, &back);`: like Undo, scripts go back to the code their recorded version names, and the files the batch's actions created leave the folder

### `crates/reiwand-editor/src/cued.rs`

- `pub fn cues(doc: &Value) -> Value {`: Every trigger the timelines and sound layers of the scene start on, each with what it starts.

### `crates/reiwand-editor/src/diverged.rs`

- `match self.dir.is_dir() {`: The folder may be gone (moved or deleted while editing): the scene is still saved there.

### `crates/reiwand-editor/src/findings.rs`

- `error.chain().map(one).fold(String::new(), |all, next| match all.is_em`: A message often holds its cause already ("I/O error: X" over X): each text shows once.

### `crates/reiwand-editor/src/hidden.rs`

- `let mut from = 0;`: What lies below an earlier cover was already named by it, and the first name of a layer is the one kept.

### `crates/reiwand-editor/src/inspect/walk.rs`

- `"numbers" if f.default.is_array() => f.sample = f.default.clone(),`: A fixed row of numbers: what to start from while it is not set (its length tells how many).

### `crates/reiwand-editor/src/outline.rs`

- `pub fn picture(doc: &Value, layer: &Value) -> Value {`: The file of the picture an image layer shows (for its thumbnail in the list of layers), or null.

### `crates/reiwand-editor/src/project.rs`

- `let batching = self.history.batching;`: in a batch the manifest follows once at its end (batch.rs); each action only completes

### `crates/reiwand-editor/src/reach.rs`

- `struct Decoder(std::path::PathBuf);`: Decodes the videos of the scene in a folder for renders, at the second each of them is at.
- `pub fn films(dir: &Path) -> std::sync::Arc<dyn reiwand_render::Films>`: What renders of the scene in this folder decode its videos with.

### `crates/reiwand-editor/src/session.rs`

- `pub(crate) fn write_all(files: &[(PathBuf, String)], mode: u32) -> Res`: Writes every file to a temporary one next to it and flushes them all before the first one takes the place of its file, in the order given, so a failure leaves the files as they were and a cut leaves each file whole; the folders are flushed last so the new names survive a cut.

### `crates/reiwand-editor/src/swarms/emits.rs`

- `pub(super) fn ramp(doc: &Value, sys: &str, index: usize, ramp: Option<`: `linear` or `smooth` writes how the force's window fades; none removes the field (smooth).

### `crates/reiwand-editor/src/swarms/salt.rs`

- `pub fn preview_reseed(scene: &mut Value, look: &Value) {`: The seed the canvas asked for with "New seed": the preview runs with it, the scene keeps its own.

### `crates/reiwand-editor/src/unborn.rs`

- Module: Whether the canvas held at second 0 shows nothing yet: every layer that would draw is a particle system that starts empty (no prewarm), so the paused preview is the bare background until the scene plays.

### `crates/reiwand-editor/tests/batch.rs`

- `assert!(large < small * 6.0, "400 adds took {large:.2} s, 100 took {sm`: Four times the actions: about 5 times the time now, 7 when each action synced the manifest.

### `crates/reiwand-editor/tests/inspector.rs`

- `assert_eq!((field("margin").widget.as_str(), &field("margin").sample),`: A row of numbers not set yet starts from as many zeros as it holds.

## crates / reiwand-format

### `crates/reiwand-format/src/build.rs`

- `let part = out.with_file_name(format!(".{}.part", out.file_name().unwr`: Written next to it and put in its place whole: a full disk or a cut keeps an earlier package.

### `crates/reiwand-format/src/contents.rs`

- `pub(crate) type Ends = (Vec<u8>, Vec<u8>, u64);`: The head and tail of a sound file and the size of the tag in front of its sound.

### `crates/reiwand-format/src/place.rs`

- `pub fn place(dest: &Path, private: bool, fill: impl FnOnce(&mut File) -> Result<()>) -> Result<()> {`: A file written beside its place and renamed over it whole. Here and not in reiwand-store because the author's source folder writes its manifest this way too.

### `crates/reiwand-format/src/source.rs`

- `let invalid = |e: reiwand_scene::SceneError| Error::Invalid {`: The message of the scene starts with "invalid scene" itself: the reason is what follows.
- `crate::place::place(&source.join(MANIFEST), false, |file| Ok(file.writ`: The author's manifest stays whole, old or new, if the write is stopped midway.

### `crates/reiwand-format/tests/fields/texts.rs`

- `let docs = include_str!("../../../../docs/specs/package/features.md");`: The table of features is a page of its own since the package reference was split into pages.

## crates / reiwand-store

### `crates/reiwand-store/src/lib.rs`

- Module: The repository side of the package format, split out of reiwand-format so a change to the store rebuilds only the programs that use it (reiwandd, reiwand-ctl, the app, the server, the phone library, reiwand-providers), not the editor nor the library. It uses one error type with reiwand-format, `reiwand_format::Error`.

### `crates/reiwand-store/tests/signed.rs`

- `#[path = "../../reiwand-format/tests/common/mod.rs"]`: The helpers that build packages for the format tests, shared rather than copied.

## crates / reiwand-ktx2

### `crates/reiwand-ktx2/src/kv.rs`

- `pub fn predicted(bytes: &[u8]) -> bool {`: Whether a BasisLZ (ETC1S) file holds a predicted frame, one that needs the frame before it. Only then is it a video: `KTXanimData` alone (which these files carry for their timing) is not.

### `crates/reiwand-ktx2/src/shapes.rs`

- `if !video {`: frames that do not lean on the one before start from a clean state each, even when the file's timing key makes the transcoder take the array for a video

## crates / reiwand-messages

### `crates/reiwand-messages/build.rs`

- `println!("cargo::rerun-if-changed={}", po.display());`: The catalogs of the languages in po/LINGUAS, read from po/<language>/reiwand-messages.po. Only those files and po/LINGUAS are watched, so editing the catalog of another program does not rebuild this crate; reiwandd, reiwand-app and reiwand-ctl do the same with their own catalog. A catalog added for a language already listed is picked up after any change to po/LINGUAS.

## crates / reiwand-mix

### `crates/reiwand-mix/src/lib.rs`

- `const GLIDE: f32 = 960.0;`: Frames a change of the master volume takes from silence to full: 20 ms, short enough to follow a slider and long enough not to click.
- `struct Gain {`: The master volume: where it is now and where it is going, a frame at a time.
- `pub fn set_gain(&mut self, gain: f32, now: bool) {`: Sets the master volume, 0 to 1: it glides there over a few milliseconds, or jumps there at once when `now`, as for the first volume of a sound that has not started.

## crates / reiwand-palette

### `crates/reiwand-palette/src/paper.rs`

- `pub const INK: Rgb = Rgb::hex(0x1c1a17);`: The ink of a light set: the text tone where a dark set has Frost.
- `pub fn paper(dark: &Palette) -> Palette {`: The light set of a dark one: the same hues, as paper (the surfaces), soft ink (secondary text) and a darker accent, every text tone at 4.5:1 or more on every surface.

## crates / reiwand-pipewire

### `crates/reiwand-pipewire/src/exporter.rs`

- `pub fn stream_state(&self, output: &str) -> Option<String> {`: The last state PipeWire gave the stream of `output`, such as Paused or Streaming.

### `crates/reiwand-pipewire/src/shared.rs`

- `pub state: Mutex<String>,`: The last state PipeWire gave the stream (Paused, Streaming…), for the logs.

## crates / reiwand-plugin

### `crates/reiwand-plugin/src/bundle.rs`

- `pub fn token(&self) -> String {`: What the user agreed to: a hash of every file, so an install refuses a plugin whose files changed after its consent was shown.

### `crates/reiwand-plugin/src/install.rs`

- `pub fn step(installed: Option<&str>, offered: &str) -> &'static str {`: How an offered version stands against the installed one: `new` (none installed), `newer`, `same` or `older`, so a consent can warn before going back.
- `pub fn open(dir: &Path) -> Result<Installed, Error> {`: Reads an installed plugin and strips its source again: the JavaScript it runs must be what the reviewed TypeScript gives, so a `js/` file changed on disk refuses the plugin.

### `crates/reiwand-plugin/src/plugin.rs`

- `pub fn parse(setting: &Setting, text: &str) -> Value {`: The value a form's text stands for: a number, a yes or no, or the text itself; `null` when the text is none of what the setting takes, which `Setting::value` then refuses.

### `crates/reiwand-plugin/src/provider.rs`

- `pub struct Reach {`: Where the plugin's requests may go beyond the public web: trusted certificates and fixed addresses (a local test server).
- `pub fn build(`: A source that lists through the installed plugin `id` with the source's options (its own settings and the ones every source has) and the key the user gave it.

## crates / reiwand-render

### `crates/reiwand-render/src/scene/paint/density.rs`

- `pub(crate) fn closing<T>(&mut self, last: bool, draw: impl FnOnce(&mut Self) -> T) -> T {`: Runs `draw` at the density of the screen when it is the last pass of the last effect of a layer that runs its other passes on the texels of its picture.

### `crates/reiwand-render/src/scene/paint/geometry.rs`

- `let [l, t, r, b] = d.layer.margin.map_or([0.0; 4], |m| m.map(|v| v.max`: The layer's margin widens the box its effects draw into, on each side in layer pixels.

### `crates/reiwand-render/src/scene/paint/kept.rs`

- `pub(crate) fn kept(&mut self, canvas: Src) -> (Target, usize) {`: Where the layers go and where the layers the engine draws over the whole scene (the glow of the canvas and the veil) begin. A scene that keeps its canvas between frames draws its layers into a texture of its own, which the canvas copies before those are drawn over it, so they reach the screen each frame without piling up in what is kept.

### `crates/reiwand-render/src/scene/rehearse.rs`

- `view.set_gpu_particles(self, false);`: The particles step on the processor here: the graphics card hands out slots and orders equal depths as its threads race, so two renders of one seed could blend translucent sprites in another order.

### `crates/reiwand-render/src/scene/rehearse/ahead.rs`

- `pub const MAX_SIMULATE: f64 = 600.0;`: The longest stretch of the scene clock a render plays through before its first frame.
- `pub fn start(&self) -> f64 {`: The second of the first frame: a seek, or with `simulate` the end of the frames played from 0.
- `pub fn ahead(&self) -> usize {`: The frames played from second 0 at the frame step before the first frame, which comes at `start` after a last shorter step when `start` is no whole number of frames.
- `pub fn moment(&self, n: usize) -> f64 {`: The second of the scene clock of the frame `n`, counting the frames played ahead.
- `pub(super) fn ahead_done(&self) -> Result<(), crate::RenderError> {`: Waits for a frame played ahead, so that a long stretch does not pile up work on the device.

### `crates/reiwand-render/src/scene/rehearse/filmed.rs`

- `pub trait Films: Send + Sync + std::fmt::Debug {`: Decodes the videos of a scene for renders made outside the daemon, which has players of its own.
- `fn length(&self, path: &str) -> Option<f32>;`: Seconds the video at this path of the package lasts, when its file says.
- `fn frame(&self, path: &str, at: f64) -> Result<RgbaImage, String>;`: The picture of the video at this path of the package at this second.
- `pub(crate) struct Filmed {`: The frames of the videos a render shows, decoded where the clock of each video is.

### `crates/reiwand-render/src/scene/stall.rs`

- `static GATE: Mutex<()> = Mutex::new(());`: Built only with the `stall` feature, which the tests of `reiwand-ctl` turn on and a release never has. With `REIWAND_TEST_STALL_BUILDS=MS` set, a package shader build holds this gate for ever, the way a build stuck in the driver holds the driver's own locks, and every later pipeline, shader module and poll of the thread that draws waits for it; the build limit becomes MS milliseconds, so the test ends in seconds.

### `crates/reiwand-render/src/scene/swarm/simplex.wgsl`

- `var<private> PERM: array<u32, 256> = array<u32, 256>(`: 3D simplex noise of the `noise_field` force: the same numbers as `simplex.rs` of the scene crate (one octave, within -1..1; the last corner takes its gradient from perm[i+1+perm[j+1+perm[k]]]).

### `crates/reiwand-render/src/scene/swarm/simulate.wgsl`

- `fn window(k: u32, t: f32) -> f32 {`: Bit k of sim.remap.y: force k's window ramps in a straight line instead of easing.
- `let tied = sim.forces[k * 4u].w > 0.5;`: A shared draw takes the frequency's random number for the scale and the phase too.

### `crates/reiwand-render/src/scene/swarm/sprite.wgsl`

- `let lead = select(0.0, 0.5 * tail, spanned || look.turn.w > 0.5);`: A segment, or a stretch anchored at its centre (look.turn.w), is centred on the particle.

### `crates/reiwand-render/src/scene/swarm/step.rs`

- `pub(super) fn share(cut: Duration, turn: u32, of: u32) -> Duration {`: How long the systems catching up after a seek may have run, together, once the one at `turn` (of `of` that catch up in this frame) is done: each gets an even share of the budget, and what one leaves goes to the next, so a later system is not left empty by the ones before it.
- `let ends = if count > 1 { share(cut(), turn, catching) } else { cut()`: One step is a frame as usual, against the whole budget; more are a catch up after a seek, which keeps to this system's share.

### `crates/reiwand-render/src/scene/tones.wgsl`

- `if item.mode.z > 2.5 {`: srgb_to_linear: the color the screen would show, glow included, read once more as sRGB.

### `crates/reiwand-render/tests/effects/harness.rs`

- `pub fn src(self, src: Value) -> Fx {`: Fields that replace those of the picture layer the effects run on (its size, margin…).

### `crates/reiwand-render/tests/effects/margins.rs`

- `const LIFT: &str = "@vertex fn vs_lift(@builtin(vertex_index) i: u32)`: Lifts the top edge of the layer by a quarter of its height, in layer coordinates, so it passes above the layer's rectangle; the bottom edge stays.
- `let Some(cut) = lifted(None) else { return };`: The 32×16 layer sits in the middle of the 64×32 canvas: rows 8 to 23, columns 16 to 47.

### `crates/reiwand-render/tests/lights/mod.rs`

- `pub fn renderer() -> Option<&'static reiwand_render::Renderer> {`: Like the scene and model tests, the light tests share one renderer with the rest of the binary: give its effect timing a wide budget, so a slow software GPU on a loaded runner does not leave an effect (refraction) out of one shot.

### `crates/reiwand-render/tests/loader.rs`

- Module: Creating the renderer and starting video on different threads must never deadlock: the graphics driver and a codec plug-in take the dynamic loader's lock and the driver's own lock in opposite orders unless first-time loading is serialised (`reiwand_core::loader`).

### `crates/reiwand-render/tests/rehearse_played.rs`

- `struct Halves;`: A video one second long: red in its first half, blue in its second.

### `crates/reiwand-render/tests/skins/grid.rs`

- `assert!(line[lit[0]].abs_diff(227) <= 1, "{line:?}");`: The pixel centre lies 0.109 texel from the centre of the column: 255 * (1 - 0.109) in stored values; with `filter_values: "light"` the same weight mixed in linear light reads 242.

### `crates/reiwand-render/tests/swarms/anchors.rs`

- `fn dash(anchor: Option<&str>) -> Value {`: One white square of side 6 moving right at 30 px/s; a stretch of 1 s adds 30 px of trail.
- `assert!(`: 30 px/s for 1 s: the centred stroke is moved forward by half of the 30 px trail.

### `crates/reiwand-render/tests/swarms/noised.rs`

- `fn formula(p: &mut Particle, t: f64) {`: One step of the formula: the acceleration of the noise read where the particle is, then the velocity and the position, as every force of the system integrates.

### `crates/reiwand-render/tests/swarms/ramps.rs`

- `assert!(c > smooth * 1.2, "linear {c} against smooth {smooth}");`: After 1 s of a 2 s life the gravity has faded in by half: a straight ramp has pushed more.

## crates / reiwand-scene

### `crates/reiwand-scene/effects/trail.wgsl`

- `let next = max(now, kept * param(0u).x);`: The newest picture stays whole: the faded copies only show where they are brighter than it.

### `crates/reiwand-scene/src/clip.rs`

- `pub(crate) fn tag_size(head: &[u8]) -> u64 {`: Bytes in front of the sound: an ID3v2 tag, which an MP3 may carry before its first frame.
- `pub fn sound_edges<R: std::io::Read + std::io::Seek>(`: The first and last `edge` bytes of a sound file, past any tag in front of it, and the size of that tag.

### `crates/reiwand-scene/src/document.rs`

- `let value: Json = serde_json::from_str(text.trim_start_matches('\u{fef`: A text editor may write a byte order mark first, which JSON does not have.

### `crates/reiwand-scene/src/layer.rs`

- `pub enum EffectDensity {`: Where the effects of a layer run: on the pixels of the screen (`screen`) or on the texels of the picture, shrunk or enlarged, with at least 4 on each side (`picture`).
- `pub margin: Option<[f32; 4]>,`: Room around the layer for its effects, in layer pixels: `[left, top, right, bottom]`.

### `crates/reiwand-scene/src/package.rs`

- `checked.inspect(|d| {`: the lighter variant comes from the same shader, checked whole above: it passes with the effect

### `crates/reiwand-scene/src/particles/drive.rs`

- `sim.remap[1] = 0;`: Bit k of the second remap word: force k's window ramps in a straight line.

### `crates/reiwand-scene/src/particles/ops.rs`

- `pub enum Ramp {`: How a force's `window` fades in and out between its two ends.
- `Smooth,`: Eases in and out, `x²(3 − 2x)` (what a window without `ramp` does).
- `Linear,`: A straight line from one end to the other.
- `pub ramp: Option<Ramp>,`: An optional block (`explicit::block`): absent and `null` both mean the smooth ramp.

### `crates/reiwand-scene/src/particles/simplex.rs`

- Module: 3D simplex noise over the standard table of 256 permutations: one octave, skewed by 1/3 and unskewed by 1/6, each corner weighed by (0.6 − r²)⁴ over the 12 edge gradients, times 32, so it stays within −1..1. The gradient of a corner at cell offset (a, b, c) is `perm[i + a + perm[j + b + perm[k + c]]] % 12`, except the last corner (1, 1, 1), which takes `perm[i + 1 + perm[j + 1 + perm[k]]] % 12`. `simplex.wgsl` of the renderer computes the same numbers on the GPU.
- `pub const SIMPLEX_PERIOD: f64 = 128.0;`: The noise adds the same value again 128 units further along all three axes at once.
- `pub fn simplex_field([x, y, z]: [f32; 3]) -> [f32; 3] {`: The three components of the noise force at `p`: N(x, y, z), N(z, x, y) and N(y, z, x).
- `pub(super) fn pushed(p: &super::Particle, [f, a, b]: [[f32; 4]; 3], z:`: The acceleration of the `noise_field` force packed as `[17, strength, scale]`, `[phase, drift, moved]` and `[mask, senses]` on a particle at depth `z`, `senses` holding `up` (`sample_y` `up`) in its first bit and `toward` (`sample_depth` `toward`) in its second (the third, `clock` `after_prewarm`, is read only by `phases`); with `up` it reads the noise at `-y` and turns the push along y, with `toward` it reads it at `-z` and turns the push in depth.

### `crates/reiwand-scene/src/particles/steer.rs`

- `pub enum OscillateRandom {`: How an oscillation draws its frequency, scale and phase for each particle.
- `Separate,`: One random number each (what an oscillation without `random` does).
- `Shared,`: One random number for the three, so a faster particle also swings wider and later.

### `crates/reiwand-scene/src/particles/strokes.rs`

- `pub enum StretchAnchor {`: Which point of a stretched sprite sits on its particle.
- `Tip,`: The front stays on the particle and the stroke trails behind (what a stretch without `anchor` does).
- `Centre,`: The middle of the stroke sits on the particle, half ahead of it and half behind.

### `crates/reiwand-scene/src/particles/wave.rs`

- `pub(super) fn window(s: &Sim, k: usize, t: f32) -> f32 {`: The fade of force `k` at the fraction `t` of a life, with the ramp its `window` asks for.
- `pub(super) fn draws(f: [f32; 4], g: [f32; 4], shared: bool, r: impl Fn`: Frequency, scale, phase (in turns) and peak of one particle's oscillation: from one random number each, or with `shared` all from the first one (the phase then scaled by `frequency / 2π`).

### `crates/reiwand-scene/src/particles/wave_tests.rs`

- `assert!(correlation(&freq, &scale) > 0.9999, "{}", correlation(&freq,`: The phase is lerp(phase)·freq/2π, a product of two rising lines: rank-perfect, nearly linear.

### `crates/reiwand-scene/src/typeset.rs`

- `pub whole: bool,`: Each glyph advance (and kerning) cut to whole pixels of the layer (`TextLayer::advances` `whole`).
- `pub enum Advances {`: How far the pen moves after each glyph: `exact` (absent, the font's advance) or `whole` (cut down to whole pixels of the layer, kerning cut toward zero).

### `crates/reiwand-scene/tests/catalog/timelines.rs`

- `let section = include_str!("../../../../docs/specs/scene/effects-newer`: The section is a page of its own since the scene reference was split into pages.

### `crates/reiwand-scene/tests/flocks/ramps.rs`

- `fn faded(ramp: Option<&str>, seconds: f64) -> f32 {`: A size pulse that rises from a floor of 0: its size is 1 − fade, so the size reads the window.
- `assert!((faded(Some("linear"), 1.0) - 0.25).abs() < 0.02, "{}", faded(`: The ramp fills the first 40% of a 10 s life: a quarter of it is 1 s, half of it 2 s.

## crates / reiwand-type

### `crates/reiwand-type/src/text.rs`

- `fn cut(&self, v: f32, cut: fn(f32) -> f32) -> f32 {`: A length in pixels of the raster, rounded by `cut` to whole pixels of the layer with `whole`.

### `crates/reiwand-type/src/text_tests.rs`

- `fn pens(text: &str, size: f32, k: f32, whole: bool) -> Vec<f32> {`: Pen positions in layer pixels of the glyphs of `text` at `size`, drawn `k` times larger.
- `fn expected(text: &str, size: f32, cut: fn(f32) -> f32, kern_cut: fn(f`: The pens the font gives at `size` layer pixels (ascender to descender), each advance and kerning `cut`.

## crates / reiwand-video

### `crates/reiwand-video/src/feed.rs`

- `fn place(&self, buffer: &gst::BufferRef, end: u64) -> u64 {`: Where a decoded buffer starts, in frames. Decoded sound is contiguous: a buffer starts where the one before it ended, counted in frames. Its timestamp, which the decoder rounds to the nanosecond, only places it after a seek, a discontinuity or when it is further away than an audio sink would align (40 ms); placing every buffer by its timestamp leaves a frame out every few buffers, a click.

### `crates/reiwand-video/src/glide.rs`

- Module: The volume of a video glides: a change takes 20 ms, sample by sample, instead of one step, which clicks. It starts where the last buffer the volume element let through ends, not at what is heard, so the buffers already queued after it do not jump. Once the sound leaves the stretch of the glide (past its end, or back before its start after a loop or a seek) the points go and the volume stays where it went: points left in stream time would glide again from the old volume on every loop.
- `struct Course {`: Where the sound is (the stream time the next buffer starts at) and the glide under way: its stretch of stream time and the volume it goes to.
- `pub(crate) fn new(volume: f64) -> Result<(gst::Element, Glide), Error>`: The audio filter of the player (scaletempo when there is one, then the gliding volume) and the handle that moves its volume, which starts at `volume`.
- `pub(crate) fn set(&self, volume: f64) {`: Glides to `volume`, 0 to 1, from where the sound is now.
- `fn watch(&self) {`: Follows the stream time of the buffers that reach the volume element: the controller places its points there. A buffer outside the stretch of the glide ends it; a flush or a new segment forgets where the sound was.

### `crates/reiwand-video/src/glide/tests.rs`

- `struct Feed {`: The glide's filter fed by hand, as playbin feeds it: buffers of 10 ms at full scale.
- `fn restart(&mut self) {`: Starts again from 0, as a loop of the video does: a flush and a new segment.
- `fn restart_at(&mut self, rate: f64) {`: Starts again from 0 with a segment that plays at `rate`.
- `fn play(&mut self, n: u64) -> Vec<f32> {`: Plays `n` buffers and gives back the levels that came out.

### `crates/reiwand-video/src/loading.rs`

- `pub(crate) fn preload_hardware() {`: Opens the plug-ins of hardware codecs now, under the loader lock held by `init`, instead of lazily on whichever thread first needs one: they ask the graphics driver for its lock when opened, which must never happen while another thread holds that lock and wants the loader's.
- `pub fn create_first_elements() -> usize {`: Creates one element of each kind a first video needs, as opening a file does (tests of the start-up order use it; it returns how many the machine has).

### `crates/reiwand-video/src/pipewire.rs`

- `pub fn stream_owner() -> (&'static str, &'static str) {`: The property every sound stream of this process carries, and its value, unique to this process. A process id cannot tell: PipeWire streams leave it out, and a sandbox numbers its own processes.

### `crates/reiwand-video/src/player.rs`

- `let start = if options.muted { 0.0 } else { options.volume };`: The volume glides in the audio filter; the player's own volume would jump and click.

### `crates/reiwand-video/src/sound.rs`

- `playbin.set_property("volume", 1.0f64);`: The volume is the mix's own, which glides; a jump of the player's volume clicks.
- `if let Some(pipeline) = playbin.downcast_ref::<gst::Pipeline>() {`: The sound pauses while its screen is covered. With GStreamer 1.26 the clock of the audio output runs on through a pause and then stands still for as long as it lasted, so after each cover the sound came back that much later; the system clock keeps time across pauses.

### `crates/reiwand-video/src/still.rs`

- `pub fn still_within(path: &Path, seconds: Option<f64>, most: u32) -> R`: A frame at `seconds` (or a tenth into the video) scaled to fit `most` pixels a side.

### `crates/reiwand-video/tests/soundtrack.rs`

- `std::thread::sleep(Duration::from_secs(2));`: A pause as long as a window covering the screen: the sound comes back at once, not that much later.
- `let mut heard = Vec::new();`: Paced faster than real time, as the sound card asks, so the decoder keeps ahead.
