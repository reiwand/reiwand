# The desktop app

## apps / reiwand-app

### `apps/reiwand-app/look/resources.rs`

- `fn tone(look: &str, name: &str) -> String {`: The tone of the dark theme: the last `"#rrggbb"` on the line of `property color {name}:`.
- `pub fn age(path: &Path) {`: Sets a file written by the build script to the epoch, so cargo does not see it as newer than the script run and rerun it once after every fill. `put` ages the look icons, theme and qrc it writes in OUT_DIR, which cxx-qt watches; `build.rs` ages `.qmlls.ini` and the crate dir when cxx-qt has just created that file, because cxx-qt also watches the whole crate dir for headers.

### `apps/reiwand-app/look/style/CheckBox.qml`

- `z: visualFocus ? 1 : 0`: Its focus ring is drawn over the neighbours that touch it.

### `apps/reiwand-app/look/style/CheckDelegate.qml`

- `z: visualFocus ? 1 : 0`: Its focus ring is drawn over the neighbours that touch it.

### `apps/reiwand-app/look/style/ComboBox.qml`

- `z: activeFocus ? 1 : 0`: Its focus ring is drawn over the neighbours that touch it.

### `apps/reiwand-app/look/style/Dial.qml`

- `z: visualFocus ? 1 : 0`: Its focus ring is drawn over the neighbours that touch it.

### `apps/reiwand-app/look/style/ItemDelegate.qml`

- `property bool marked: false`: Chosen but not lit: the item chosen in a panel that does not have the keyboard.

### `apps/reiwand-app/look/style/RadioButton.qml`

- `z: visualFocus ? 1 : 0`: Its focus ring is drawn over the neighbours that touch it.

### `apps/reiwand-app/look/style/ScrollView.qml`

- `function reveal(item) {`: The keyboard is followed: a control that takes it inside this scroll (and no deeper one) is brought into view with its focus ring.
- `readonly property Connections follower: Connections {`: Held in a property: an object declared inside a ScrollView becomes its content, and with two pieces of content it no longer takes a ListView as its own flickable.

### `apps/reiwand-app/look/style/SpinBox.qml`

- `z: activeFocus ? 1 : 0`: Its focus ring is drawn over the neighbours that touch it.

### `apps/reiwand-app/look/style/Switch.qml`

- `z: visualFocus ? 1 : 0`: Its focus ring is drawn over the neighbours that touch it.

### `apps/reiwand-app/look/style/TabButton.qml`

- `z: visualFocus ? 2 : 0`: Above the other tabs, which a TabBar's list puts at 1, so its focus ring shows whole.

### `apps/reiwand-app/look/style/TextArea.qml`

- `z: activeFocus ? 1 : 0`: Its focus ring is drawn over the neighbours that touch it.

### `apps/reiwand-app/look/style/TextField.qml`

- `z: activeFocus ? 1 : 0`: Its focus ring is drawn over the neighbours that touch it.

### `apps/reiwand-app/look/style/ToolButton.qml`

- `implicitHeight: Look.desk ? Look.toolHeight : Math.max(implicitBackgro`: In the editor's denser measures every tool button is exactly as high, with text or without.

### `apps/reiwand-app/qml/CoverView.qml`

- `readonly property bool plays: scene || ["web", "video"].includes(from.`: scenes, web pages and videos play on the cover while the pointer rests on it

### `apps/reiwand-app/qml/CreateBand.qml`

- `WheelHandler {`: Over the titles and the gaps of the band, the wheel moves through the row in use, unless the band is taller than its room and the wheel has to scroll it.

### `apps/reiwand-app/qml/CreateData.qml`

- `readonly property var hints: page.all && !page.every.grid.activeFocus`: In "All my projects" the projects open and have actions only from their grid; the search field and Back lead down to it.

### `apps/reiwand-app/qml/CreateRow.qml`

- `property bool wheels: true`: Off when the page scrolls as one: the wheel then scrolls it instead of turning the row.

### `apps/reiwand-app/qml/CreateScroll.qml`

- `Item {`: The recent projects above, the ways to start below. When the room under the recent projects is shorter than one row of tiles (a small or scaled screen), both share one scroll that ends over the footer and follows the row in use, so starting a new one stays in reach.
- `const first = row === rows.scene || row === rows.learn;`: The first row of the band shows with its tabs; a later one from its own heading.
- `function reveal(item) {`: Any item that takes the keyboard inside the scroll (a tab, a button) is brought into view.

### `apps/reiwand-app/qml/ExploreBar.qml`

- `readonly property bool focused: [filter, search, link, off, toggle].so`: Down from any control of the bar goes back to the wallpapers, as the bar of keys says.

### `apps/reiwand-app/qml/FirstStart.qml`

- `readonly property bool besides: banded && explore.width + Look.e6 + si`: the other paths sit beside Explore only when they fit; otherwise they go under it
- `readonly property var paths: [explore].concat(Array.from(side.children`: The bar follows the focus: the shelf of examples moves and sets, a path opens its page.

### `apps/reiwand-app/qml/KeyWalk.qml`

- `function check(name) {`: A list, or an editable choice whose text field takes the keyboard, counts as reached through what is inside it.

### `apps/reiwand-app/qml/LibraryPage.qml`

- `readonly property bool showsOptions: opened === ""`: The header steers the list that rotates on the desktop from here.

### `apps/reiwand-app/qml/LibrarySearchCheck.qml`

- `Timer {`: Types a word on the shelf of All, adds a letter that leaves few or no results and deletes it again: the covers of the word must come back without moving the shelf.

### `apps/reiwand-app/qml/LibrarySort.qml`

- `Math.floor(322122547 + Math.random() * 1503238552)`: The library orders by the id times the seed, modulo 2^31 - 1. A seed near either end leaves a small library almost in the order it was added, so the seed comes from the middle 70 %.

### `apps/reiwand-app/qml/Note.qml`

- `Text {`: Wrapping, the words take the width the note is given: in whole pixels, so that on a fractional scale the width the row reports back stays the one it got.

### `apps/reiwand-app/qml/Notices.qml`

- `text: notices.refusal.split("\n")[0]`: the first line only: a failed plugin sync carries its stack, whole under the source's Details

### `apps/reiwand-app/qml/NowTask.qml`

- `property real room: parent && parent.room !== undefined ? parent.room`: The width its lines may take from the right edge, the content column's (from the now block): they wrap there and never reach the menu.
- `function rows(jobs) {`: A few rows at most, so a burst of jobs never runs off the window; the rest are counted.

### `apps/reiwand-app/qml/NowWidthCheck.qml`

- `QtObject {`: The lines of the now block wrap inside the content column: a failed job with a long reason, or a list with a long name, never runs over the menu on the left.

### `apps/reiwand-app/qml/OptionMenu.qml`

- `Component {`: A heading names the entries under it; it cannot be chosen.

### `apps/reiwand-app/qml/OutputLoudness.qml`

- `VolumeSlider {`: The volume of a screen whose wallpaper has sound, with its mute: it sends what is chosen a moment after the pointer stops, and the state coming back does not move it while it is held or while what it sent is on its way.

### `apps/reiwand-app/qml/PackageDockPanels.qml`

- `Item {`: The panels of a package's workbench, each a unit made once that goes to the group holding it: the preview, the files, its options or presets, Try, the inspector, the player, problems and the four panels of the wallpaper.

### `apps/reiwand-app/qml/PackageDocks.qml`

- `Item {`: The workbench of a package that is not a scene (web, image, video, preset): the same groups and layouts as the scene editor, in the Wallpaper layout, with the panels such a package has. The panels of a scene (layers, effects, timeline…) are left out of its tree.
- `property string lastUnit: ""`: The panel that had the keyboard last: the Window menu and its keys act on it while the keyboard is in the menus.
- `readonly property string kind: page.kind`: The package is read after the page is made: the layout is chosen once its kind is known. A package that is not a scene always opens in Wallpaper (approved decision 3); the author moves to another layout while it is open. Each kind keeps its own arrangement of every layout (and the layouts the author saves there), in a file apart from the scene's.
- `model: layout.view.windows.length`: By count, so choosing another tab of a window does not open it again.

### `apps/reiwand-app/qml/PackageKeepCheck.qml`

- `QtObject {`: A package keeps its arrangement in a file of its kind: moving one of its panels is read back there, and the scene's layouts are left as they were.

### `apps/reiwand-app/qml/PackagePage.qml`

- `readonly property bool dense: true`: The same top bar as a scene: menus as words, the layouts and the status bar with keys.

### `apps/reiwand-app/qml/PackagePreview.qml`

- `Rectangle {`: One compact row, as the scene canvas bar: the quality the preview is drawn at, its frame rate and Reload (what it does is in its tooltip).

### `apps/reiwand-app/qml/PanelHeading.qml`

- `QQC2.Label {`: A heading inside a panel of the editor: on the workbench a section head is no bigger than the words around it and the panel's tab (13 px, semibold), below the window's title. It sets one font size (Kirigami's heading sets a point size, and a pixel size over it warns on every frame).

### `apps/reiwand-app/qml/PanelWords.qml`

- `Column {`: the title and text of a SmallPanel; unpadded panels (menus) inset them like the options under them

### `apps/reiwand-app/qml/PlaylistsPage.qml`

- `readonly property var screens: App.state.outputs ?? {}`: The header steers the list that rotates on the desktop from here.

### `apps/reiwand-app/qml/ProvidersPage.qml`

- `Binding {`: the opaque page background belongs to the inner steps (add, details, more options), like Settings; the list, even without sources, shows the wallpaper like every other page of the menu

### `apps/reiwand-app/qml/Publish.qml`

- `property Item host: null`: The Review panel of the workbench, when the steps live there instead of on a page of their own.

### `apps/reiwand-app/qml/SceneAssetGroup.qml`

- `QQC2.ItemDelegate {`: The head of a group of assets of one kind: a caret, the kind and how many; a click folds or opens the group.

### `apps/reiwand-app/qml/SceneAssetKinds.qml`

- `Flow {`: The kinds of asset the list of assets can be narrowed to, as filter words: "All" and each kind the scene has, the one in use with the mark under it.

### `apps/reiwand-app/qml/SceneAssets.qml`

- `readonly property var shown: assets.filter(asset => (kinds.current ===`: The assets in groups by kind, each folded or open with a click on its head.

### `apps/reiwand-app/qml/SceneBenchCheck.qml`

- `function mended(file, text, said) {`: A file with one broken layout: the others are kept, the notice names it, and it is written again.

### `apps/reiwand-app/qml/SceneBenchKeys.qml`

- `Item {`: The keys of the workbench: F6 and Shift+F6 take the keyboard to the next or previous group (in the order of the tree, left to right and top to bottom, folded rails included), Ctrl+Tab and Ctrl+Shift+Tab to the next or previous tab of the group that has it, F11 enlarges its panel, and Esc folds a panel unfolded from the rail.
- `function groupAt(step) {`: The groups in the order of the tree; a side folded into a rail is one stop, in the place of its groups, which unfolds its first panel, and leaving it folds it again.
- `if (here < 0 && area.lastUnit)`: From the menus the keyboard goes on from the panel that had it before.
- `if (!next.rail) {`: The keyboard leaves an unfolded panel before it folds back, or it would follow its items.
- `function enter(group, unit) {`: The keyboard goes into the panel shown, where the keys of the status bar work: its list, else the area that takes the keys, else its first control; the tab only when the panel has none.
- `onActivated: keys.view.maximise(keys.view.maximised || keys.area.focus`: The panel that had the keyboard last when none has it now (a tab just changed, the menus).

### `apps/reiwand-app/qml/SceneBenchKeysCheck.qml`

- `QtObject {`: The keys of the workbench, each taken from the shortcut that holds it in the page: F6 and Shift+F6 move the keyboard between groups, Ctrl+Tab and Ctrl+Shift+Tab between the tabs of a group, F11 enlarges the focused panel and gives it back, Ctrl+1 … Ctrl+6 choose the factory layouts and the arrows move a focused edge, ten times as far with Shift; the menu key opens a tab's menu. After F6 in every layout, the keys of the panel work at once.
- `function gather(item, out) {`: Every shortcut that is on in what the window shows, by its sequence (the top bar is drawn outside the page); an instantiator gives the ones it made.
- `const landed = String(page.Window.activeFocusItem);`: F6 lands in the panel, where its keys work, not on its tab.
- `function panels(area) {`: In each of the six layouts, F6 lands in every group where the keys of the status bar work: the canvas, Layers and Assets take the arrows, and Space plays the timeline.
- `function tabMenu(area) {`: The menu key and Shift+F10 on a tab open the tab's menu, not the menu of a panel's own shortcut.

### `apps/reiwand-app/qml/SceneBlueprint.qml`

- `Item {`: The blueprint of a layout: a box per group, drawn from the same tree that builds the workbench; the group of the canvas is filled.

### `apps/reiwand-app/qml/SceneBoundsCheck.qml`

- `function strays() {`: Visible items of the page, outside the workbench, that draw over it.
- `function spills(item, body, found) {`: Visible items of a panel laid out past the body of its group, unless an item between them clips.
- `for (let at = 0; at < area.layout.groups.length; at++) {`: A rail draws icons only; the panel it unfolds is a group of its own. Each group is drawn by the item of the same place, which a lookup by panel could miss while a side is folded.
- `function settled() {`: Run once the window has drawn a frame, so every layout has placed its items.

### `apps/reiwand-app/qml/SceneCanvas.qml`

- `onShownChanged: App.checking || settle.restart()`: While the window is being resized the stream is asked for once the size rests, not at every step.
- `color: "white"`: Over the scene's own background, light in either theme.

### `apps/reiwand-app/qml/SceneCanvasBar.qml`

- `display: bar.width < Look.smallPanel * 2 ? QQC2.AbstractButton.IconOnl`: Like Capture, only its icon on a narrow canvas.

### `apps/reiwand-app/qml/SceneCanvasTime.qml`

- `Rectangle {`: The time of the canvas while the Timeline panel is out of view: live or paused at the playhead, the clock, the playhead, a restart, a new seed, a capture, the time of day the canvas sees and the canvas clock menu.
- `readonly property bool narrow: width < Look.e8 * 13`: A narrow canvas keeps the buttons as icons and drops the time of day, so the row stays inside.

### `apps/reiwand-app/qml/SceneCanvasWait.qml`

- `Timer {`: A stream that gives no picture leaves the canvas on its color for good: after a while without one, connect to it again once, then ask the service for a new stream, and say so in the log.
- `readonly property Connections moved: Connections {`: The service makes a stream again by itself (a GPU buffer it could not allocate, PipeWire back after a restart) and says where it is now: the canvas follows it, or it would wait for the old one.

### `apps/reiwand-app/qml/SceneCanvasWaitCheck.qml`

- `QtObject {`: A canvas whose stream never gives a picture connects to it again, then asks for a new stream; a stream that gives pictures is left alone. A stream the service made again is followed to its new node.

### `apps/reiwand-app/qml/SceneCheck.qml`

- `if ("reap" in made)`: A check that rebuilds much in one go may let what it dropped go between its steps.

### `apps/reiwand-app/qml/SceneCheckLine.qml`

- `RowLayout {`: A check box whose words wrap in the panel's width, the first line on the middle of the box: a long sentence never sets the width of a narrow panel. A click on the words checks it as well.

### `apps/reiwand-app/qml/SceneCodePanel.qml`

- `readonly property bool keyTarget: file === null`: Empty, the panel itself takes the keyboard (F6, Tab) and reads its hint; with a file, its controls do.
- `Keys.onShortcutOverride: event => event.accepted = code.file !== null`: Ctrl+S anywhere in the panel (the file list, a button) saves the open file, not the scene.

### `apps/reiwand-app/qml/SceneCost.qml`

- `ColumnLayout {`: The Cost panel: what the scene costs to draw, gathered from where each cost was shown before. Scene: the quality levels and the scene's budget; Particles: the budget of each system; Lights: the lights and lit layers per level; 3D: the models; Effects: the effects of the layer in hand. The number of a single layer stays in the Inspector.
- `Layout.fillWidth: true`: The tabs scroll in a narrow panel instead of widening it.
- `component CostPage: QQC2.ScrollView {`: One tab of the panel: its pieces in a column that scrolls.

### `apps/reiwand-app/qml/SceneCoverBeside.qml`

- `ColumnLayout {`: Another cover at rest, beside the package's own in How it will look, to see it as it will sit in a list: the thumbnail of one of the scenes that come with the app, dimmed as covers not chosen are.

### `apps/reiwand-app/qml/SceneCoverPanel.qml`

- `Rectangle {`: How it will look: the cover of the package as a library shows it (its thumbnail, title and kind), next to another cover at rest when there is room, "Update the thumbnail" from the canvas, "Record 6 s" for the animated preview, and the package's thumbnail, animated preview and accent fields.
- `Layout.preferredHeight: Math.max(Math.min(width * 9 / 16, scroll.avail`: A short group keeps the whole picture, and its words, in sight.
- `QQC2.ToolButton {`: Six seconds from the second the preview is on, as a WebP that keeps every color.

### `apps/reiwand-app/qml/SceneCoverScreensCheck.qml`

- `QtObject {`: How it will look sets the cover next to another one at rest and offers Record 6 s; the Screens panel maps the thumbnail onto each chosen screen, two for two side by side.

### `apps/reiwand-app/qml/SceneCurves.qml`

- `Rectangle {`: The Curves panel: the curve editor of the line in view in the Timeline and, for what is chosen, the curves along the life of its particles, the light of a lamp against the distance or the smoothing of the chosen link (a bound field), the same control as in the Inspector.
- `onSystemChanged: mode = system ? "life" : mode`: Choosing a particle system, a lamp or a link shows its curves; Keys is a click away.

### `apps/reiwand-app/qml/SceneCurvesFalloff.qml`

- `ColumnLayout {`: The light of the chosen lamp against the distance, in the Curves panel; its radius and falloff are set in the Inspector's Light section, where the same graph is.

### `apps/reiwand-app/qml/SceneCurvesLife.qml`

- `ColumnLayout {`: The curves along the life of the particles of one system, in the Curves panel: the same editor the Inspector has, fed with the same query and actions.

### `apps/reiwand-app/qml/SceneDockPanels.qml`

- `Item {`: The panels of the workbench, each a unit that goes to the group holding it: the ones other parts reach are made at once, the others the first time they show.

### `apps/reiwand-app/qml/SceneDockSheets.qml`

- `Item {`: The panels of the package as a wallpaper: its sheet, its texts, how it will look and the review before publishing; each made the first time it shows, then kept in the group holding it.

### `apps/reiwand-app/qml/SceneDocks.qml`

- `property string lastUnit: ""`: The panel that had the keyboard last: the Window menu and its keys act on it while the keyboard is in the menus.
- `function underCanvas() {`: The timeline is a footer while its group sits right under the canvas, in the canvas's column.
- `model: layout.view.windows.length`: By count, so choosing another tab of a window does not open it again.

### `apps/reiwand-app/qml/SceneDocksCheck.qml`

- `property var reap: () => {}`: Given by SceneCheck, the only one that reaps (after the page that opened it returned).
- `reap();`: Each move rebuilds the groups; let the ones it dropped go now, not at the end of hundreds of moves.

### `apps/reiwand-app/qml/SceneDropCheck.qml`

- `const shut = layout.closed.slice();`: A layout keeps closed the panels its work does not use; the others close and come back.

### `apps/reiwand-app/qml/SceneDropFiles.qml`

- `readonly property int soundsAtMost: 8`: The sound layers a scene plays at most (MAX_SOUNDS of the scene format).
- `readonly property var others: ["hdr", "exr", "ttf", "otf", "ttc", "otc`: What the editor imports besides the kinds above (asset_kind of the editor).
- `function take(files) {`: Many files dropped at once are one change, undone in one go, and the sounds stop where the scene stops playing them; the notice says how many were left out.
- `if (actions.length === 1 || actions.length > 1 && page.editor.error !=`: A file the editor refuses undoes the whole step: then the others go in one by one.

### `apps/reiwand-app/qml/SceneEditorTones.qml`

- `QtObject {`: The tones of the editor: taken from the thumbnail of the scene being edited (the app's own set when it has none), dark or, as an editor preference, light. Leaving the editor gives back the tones the app had.

### `apps/reiwand-app/qml/SceneEffectMaskTune.qml`

- `SceneValueRow {`: The rows keep the label column of the mask's own rows above, and nothing here asks for more width than a narrow panel has.

### `apps/reiwand-app/qml/SceneEffectRow.qml`

- `QQC2.ItemDelegate {`: One effect of a layer's stack: a row of the workbench's density with its name and, on the right, what happens to it on the device the preview is seen as (left out, frozen or lighter).

### `apps/reiwand-app/qml/SceneEffectStack.qml`

- `ColumnLayout {`: The effects of a layer, in their order: pick one to see its values, add one from the catalog. The Effects panel and the inspector's Effects section both draw it.

### `apps/reiwand-app/qml/SceneEffectsPanel.qml`

- `Rectangle {`: The Effects panel: the effect stack of the layer chosen (or of the layer of the effect chosen), each effect with its values and its cost per level, the catalog, and the package's own effects.
- `function follow() {`: Choosing an effect anywhere (in Layers, on the canvas) opens it in the stack.

### `apps/reiwand-app/qml/SceneFilesCheck.qml`

- `function dropping() {`: Many files dropped at once: one step, the sounds stop at the scene's limit, the rest is told.
- `const notice = drop.page.notice ?? "";`: The page given to the drop is a copy of the host, so its notice is read back from the drop.

### `apps/reiwand-app/qml/SceneFold.qml`

- `QQC2.ToolButton {`: The header of a section: a caret and the title, which open or fold it with a click, Space or Enter. It is a plain header, not a lit button, open or folded.

### `apps/reiwand-app/qml/SceneFolds.qml`

- `QtObject {`: How the sides of the workbench fold into rails: which nodes are sides, what each takes at least, the strip a folded side becomes and where its panel unfolds.
- `function floorOf(side) {`: What a side takes at least the way it folds: its widest panel across a row, a foot bar down a column. Only fixed floors count, so folding a side never makes it unfold again.
- `function sides(tree) {`: The nodes beside the canvas at every level of the tree, with the way they fold and their side.

### `apps/reiwand-app/qml/SceneFoot.qml`

- `property bool footer: true`: Under the canvas the timeline folds to its bar while nothing is keyed, as a footer; anywhere else it is a panel like the others and keeps its whole place.
- `readonly property bool narrow: (page.layout?.width ?? DeskLook.folds)`: On a narrow window the footer starts folded even with keys, to give the canvas its room.
- `function step(event) {`: Keys of the timeline, wherever the keyboard is in it: Space plays or pauses, Home and End go to the start or the end, the arrows step a tenth of a second, a second with Shift.

### `apps/reiwand-app/qml/SceneGraphBody.qml`

- `ColumnLayout {`: The curve editor: the curves of the keyed values part by part, with handles, several keys at once, copy and paste. The same piece draws the Curves panel and the curve editor dialog.
- `property bool live: visible`: Whether the curves follow the scene as it changes, and whether the keys of the editor work.
- `readonly property bool compact: width < Look.smallPanel * 2`: A narrow editor keeps few tools on its row (the Curves panel in a small group).

### `apps/reiwand-app/qml/SceneGraphButton.qml`

- `onClicked: {`: With the Curves panel on the workbench the button brings it into view; without it, the curve editor opens as a dialog.

### `apps/reiwand-app/qml/SceneGraphMore.qml`

- `QQC2.ToolButton {`: The "⋯" of the curve editor's row in a narrow panel: the tools that left the row.

### `apps/reiwand-app/qml/SceneGraphTools.qml`

- `readonly property bool compact: graph.compact && !wide`: In a narrow panel only Straighten, Fit and "⋯" stay on the row; "⋯" holds the rest, and its "Stretch or scale…" puts the whole row back until it is chosen again.

### `apps/reiwand-app/qml/SceneGrid.qml`

- `GridLayout {`: Two columns of names and their controls, in a panel of any width: the names wrap in a column of at most the workbench's name width (less in a narrow panel), so a long name never pushes its control past the panel's edge.
- `if (item.wrapMode === undefined || item.text === undefined || item.pre`: The names are the words of the grid: anything with text that wraps and is not pressed.

### `apps/reiwand-app/qml/SceneGrip.qml`

- `Keys.onLeftPressed: event => across ? event.accepted = false : nudge(-`: An arrow moves the edge a little; with Shift, ten times as far.

### `apps/reiwand-app/qml/SceneGroup.qml`

- `readonly property bool rail: held?.rail === true`: A folded side: icons on a strip; the one unfolded is drawn over the workbench on its own.
- `function measure() {`: The tabs that do not fit on the strip go to its "⋯" menu, in their order; the tab shown always keeps its place on the strip.
- `readonly property bool flat: ["top", "bottom"].includes(group.held?.si`: icons in a row
- `readonly property real knob: DeskLook.strip + Look.e1 - 2 * Look.ringR`: rings fit the clip
- `y: Look.ringRoom`: a flat rail made taller keeps its icons at the top

### `apps/reiwand-app/qml/SceneGroupTab.qml`

- `QQC2.TabButton {`: A tab of a workbench group: the panel's icon and name, dragged to another place, with its menu on the menu key, Shift+F10 or a right click, and the accent mark when its group has the keyboard.
- `Keys.onShortcutOverride: event => event.accepted = menuKey(event)`: The tab claims its menu keys before the window-wide ones of a panel (Layers) can take them.

### `apps/reiwand-app/qml/SceneHearingCheck.qml`

- `function curvesShow(pointer) {`: The Curves panel shows the smoothing of the chosen link and changes it; with no link the panel is unchanged.

### `apps/reiwand-app/qml/SceneIdsCheck.qml`

- `const pasted = naming.cleaned("Ñandú Tree-2 😀مرحبا" + "x".repeat(40));`: What a user types or pastes turns into an id instead of being refused without a word.

### `apps/reiwand-app/qml/SceneInputHead.qml`

- `Layout.minimumWidth: head.editor === null ? 0 : Math.min(implicitWidth`: On the workbench the names of one-row values make a column of their own, so the editors beside them line up, also below an indented group; a row too narrow for it takes room from the name first. (A width read from the row would feed back into it.)
- `z: {`: Above its neighbours (Default, ◇) while it has the keyboard, so its focus ring shows whole.
- `Layout.preferredWidth: 0`: The editor takes what the name leaves, down to its own floor; only below that does a narrow row take room from the name.

### `apps/reiwand-app/qml/SceneInputs.qml`

- `Rectangle {`: The Inputs panel: what the scene would get from its user while it is tried here: the pointer and clicks over the canvas, the sound, the time of day, its triggers and the simulated player.
- `SceneBandMeter {`: The bands of what plays on the computer, as the scene hears them.
- `Layout.leftMargin: -Look.ringRoom`: Its words start under the heading above; the room for focus rings goes outside.

### `apps/reiwand-app/qml/SceneInputsTime.qml`

- `ColumnLayout {`: The time of day the preview sees, and the triggers the scene starts on, fired by hand: the two inputs a scene gets from the moment it is shown and from what happens around it.

### `apps/reiwand-app/qml/SceneKeysCheck.qml`

- `property int kit: -1`: The factory layout walked next with Tab (-1 before the walk of the editor's own pieces) and the arrangement to give back after the six.
- `readonly property var regions: ["SceneGroup", "SceneLayers", "SceneCan`: The regions the Tab key reaches; a panel never shown is not made yet and is left out.
- `function layouts() {`: Each of the six layouts, chosen on one tick and walked with Tab on the next, once its groups are made: every control is reached, the canvas, the lists and the foot among them.

### `apps/reiwand-app/qml/SceneLayerBlend.qml`

- `RowLayout {`: The blend mode and the opacity of the chosen layer at the head of Layers, as the inspector has them, to change while looking at the stack.

### `apps/reiwand-app/qml/SceneLayerFields.qml`

- `SceneEffectsCard {`: While the workbench has the Effects panel, the layer's effects are there.

### `apps/reiwand-app/qml/SceneLayerFiles.qml`

- `readonly property var kinds: [["image", App.tr("Picture…"), "image-x-g`: [kind, words, icon] of each layer made from a file, also offered in the top bar's Layer menu.

### `apps/reiwand-app/qml/SceneLayerRow.qml`

- `QQC2.ItemDelegate {`: One layer in the list of layers: a row of the workbench's density with the handle to drag it, its thumbnail (the picture of an image layer, the icon of its kind otherwise), its name, what it is and the buttons that hide and lock it (and show it alone, while that is on or the row is in use).
- `readonly property bool shown: index < 2 || on || row.hovered || row.Li`: Solo keeps its place while it is out of sight, so the eyes and locks of every row stay in one column.

### `apps/reiwand-app/qml/SceneLayout.qml`

- `property var absent: []`: Panels a page does not have (a package that is not a scene has no layers, effects or timeline): left out of the tree it draws; it saves only in a place of its own (desks.place).
- `readonly property var canvasRoom: [Look.sideRight * 2.5, Look.sideRigh`: The room the canvas wants before sides fold into rails (1366 × 768 folds, 1600 × 900 not).
- `"floors": ["canvas"].concat(units).reduce((all, unit) => Object.assign`: Each panel's floor: the canvas, the inspector and the sheet are wider than the rest, and the timeline while unfolded needs its whole bar.

### `apps/reiwand-app/qml/SceneLayoutName.qml`

- `Kirigami.PromptDialog {`: Names a layout of the author: a new one made from the workbench as it is ("Save as new layout…"), or one already saved ("Rename…"). The name is refused, with its reason, when it is empty, starts or ends with a space or is taken by another of the author's layouts.

### `apps/reiwand-app/qml/SceneLayoutOwn.qml`

- `Kirigami.Dialog {`: The layouts the author saved, each with its blueprint, "Rename…" and "Remove". Removing one asks once more in its row, since it cannot be undone.

### `apps/reiwand-app/qml/SceneLayoutWord.qml`

- `QQC2.ToolButton {`: One layout in the top bar of the editor: its blueprint and its name; the layout in use is lit and carries the accent mark. A click (or Ctrl and its number) changes the workbench to it.

### `apps/reiwand-app/qml/SceneLayoutWords.qml`

- `Row {`: The layouts in the top bar of the editor: the six it comes with and, when one of the author's is in use, that one. Ctrl+1 to Ctrl+6 choose the six, Ctrl+7 to Ctrl+9 the author's first three. When the bar is short of room only the layout in use keeps its name.
- `readonly property real names: shown.filter(entry => entry !== layout.c`: How much narrower the row is with only the layout in use named.

### `apps/reiwand-app/qml/SceneLayoutsCheck.qml`

- `QtObject {`: Each of the six layouts: it builds with every panel once (in a group or closed) and the canvas alone above its floor; each panel it holds moves to each side its menu offers and back; one panel goes to a window of its own and returns; and what is changed is saved and read back the same.

### `apps/reiwand-app/qml/SceneLazyUnit.qml`

- `SceneUnit {`: A panel that is made the first time its unit shows and then kept, so the editor opens without making the panels no layout in use shows.

### `apps/reiwand-app/qml/SceneLeftOut.qml`

- `Rectangle {`: Under the canvas, the effects the preview leaves out and why, as the screens of the desktop say them: an effect too slow for this graphics card at the size of the canvas is not drawn, and the canvas would show the scene without it with no word.

### `apps/reiwand-app/qml/SceneLeftOutCheck.qml`

- `QtObject {`: Under the canvas, an effect the preview leaves out is said, with the reason the desktop gives for its screens, and nothing shows while the preview draws every effect.
- `const said = Qt.createComponent("LeftOut.qml").createObject(strip, {`: The same words as the screens of the desktop: in English the line as the daemon says it.

### `apps/reiwand-app/qml/SceneListEditor.qml`

- `QQC2.Label {`: In a narrow row the count gives way (it elides) and Add keeps only its icon, so nothing is drawn under the buttons.

### `apps/reiwand-app/qml/SceneLookPanel.qml`

- `Rectangle {`: The See as panel: the preview as the daemon draws it on a device, on battery or with reduced motion, the two levels to compare and the effects on that device (the canvas bar's "See as").
- `anchors.fill: parent`: The rows sit where they did, with room inside the scroll for their focus rings.

### `apps/reiwand-app/qml/SceneMenuWords.qml`

- `QtObject {`: What each menu of the editor's top bar holds. Every entry does what a panel, a bar or a key of the editor already does; the menus only gather them.
- `function namesOf(page) {`: A package that is not a scene has no layers and no canvas of its own to zoom.
- `function back(page) {`: Back to the page the editor was opened from, as the top bar's first button.
- `const unit = area.focusUnit || (layout.groupOf(area.lastUnit) ? area.l`: The panel in use: the one with the keyboard, or the one that had it before the menus did.
- `const kinds = [[App.tr("Scene"), ["layers", "assets", "properties", "e`: The panels under the kind of work they belong to; a panel of none goes last.

### `apps/reiwand-app/qml/SceneMenus.qml`

- `Row {`: The menus as words of the editor's top bar: File, Edit, Layer, View and Window, each opened with a click, Alt and its underlined letter, or Alt alone and the arrows; in a window narrower than DeskLook.folds they fold into one "Menu".

### `apps/reiwand-app/qml/SceneMultiline.qml`

- `function unbroken(text) {`: A run of this many characters with no space or line break is wrapped anywhere: wrapping it at word boundaries, which it has none of, takes Qt seconds (half a minute for a pasted megabyte) and freezes the window. Text with words keeps wrapping between them.
- `function paste() {`: Paste reads the clipboard first, so the wrap is chosen before the text is laid out.

### `apps/reiwand-app/qml/SceneNumberText.qml`

- `QQC2.TextField {`: A number in a narrow field: at rest it shows from its first digit, never the tail of a long number scrolled into view; when it does not fit, the whole value is in the tooltip.

### `apps/reiwand-app/qml/SceneNumbers.qml`

- `RowLayout {`: A fixed row of numbers, such as the room of a layer for its effects ([left, top, right, bottom]): one field each. While the row is not set the fields start from its sample, and the first change sets the whole row; Default in the head of the field clears it again.

### `apps/reiwand-app/qml/ScenePreviewPanel.qml`

- `Layout.topMargin: Look.ringRoom`: Clear of the focus ring of the button above.

### `apps/reiwand-app/qml/SceneProblems.qml`

- `property string scriptError: SceneScriptFault.of(page)`: A script of the preview that stopped with an error is a problem too, first in the list.

### `apps/reiwand-app/qml/SceneProblemsCheck.qml`

- `const failed = Qt.createComponent("SceneProblems.qml").createObject(pa`: A script that stopped with an error is a problem of its own, with its line, and counts.

### `apps/reiwand-app/qml/SceneRename.qml`

- `function cleaned(text) {`: What is typed or pasted becomes an id: lower case, without accents, spaces and dashes as _, other signs left out, at most 32.

### `apps/reiwand-app/qml/SceneReviewPanel.qml`

- `Rectangle {`: The Review panel: the path to publishing inside the workbench, its three steps one under the other (check the package and answer its questions, sign it, choose where it goes and publish), the same steps that had a page of their own. Publish… brings the Wallpaper layout with this panel in sight.

### `apps/reiwand-app/qml/SceneRowFit.qml`

- `RowLayout {`: A row of words and controls that fits a narrow panel: its words (labels, the words of check boxes) and its drop-down lists may get narrower than they would like, down to a floor, wrapping or eliding, instead of pushing the other controls past the panel's edge.

### `apps/reiwand-app/qml/SceneScreensMap.qml`

- `Item {`: The map of the chosen screens in the Screens panel: the scene's thumbnail cut into the part each screen shows, placed as the screens sit, each with its name. It shows the same parts the canvas frames (the query `spread`); without a thumbnail each part is a plain tile.
- `readonly property var bounds: parts.length === 0 ? [0, 0, 1, 1] : (lef`: The box around every screen, in pixels of the canvas: the map fits it to its width.

### `apps/reiwand-app/qml/SceneScreensPanel.qml`

- `Rectangle {`: The Screens panel: the canvas over one, two or three screens or the author's own, spread over every screen, with a map of the scene's thumbnail cut into what each screen shows, and the guide of a screen shape (the canvas bar's "Several screens" and "Guide").

### `apps/reiwand-app/qml/SceneScriptBody.qml`

- `Keys.onShortcutOverride: event => event.accepted = event.matches(Stand`: Ctrl+S saves this file (the Code panel's Save), not the scene, while the text has focus.

### `apps/reiwand-app/qml/SceneSeeAs.qml`

- `onClicked: {`: With the See as panel on the workbench the button brings it into view; without it, the panel opens under the button.

### `apps/reiwand-app/qml/SceneShaderBody.qml`

- `Keys.onShortcutOverride: event => event.accepted = event.matches(Stand`: Ctrl+S saves this file (the Code panel's Save), not the scene, while the text has focus.

### `apps/reiwand-app/qml/SceneShaderCheck.qml`

- `code.shader.area.forceActiveFocus();`: Ctrl+S in the Code panel is the file's Save: the text claims it before the scene's shortcut.
- `const inside = item => Array.from(item.children).reduce((found, one) =`: The same on the list of files and on the panel itself, before the text ever had the keyboard.

### `apps/reiwand-app/qml/SceneSheet.qml`

- `Rectangle {`: The Wallpaper sheet: the package's own data (what the inspector shows for the package) in sections, with their names on the left to jump to each one.
- `readonly property bool packaged: page.packagePage !== undefined`: A package that is not a scene puts its own settings (kind, entry page, framing, playback) first.
- `FocusList {`: One Tab stop: the arrows move through the sections, Enter or Space goes to one.

### `apps/reiwand-app/qml/SceneStage.qml`

- `SceneCanvasTime {`: The time of the canvas, at its foot, while the Timeline panel is out of view.

### `apps/reiwand-app/qml/SceneStartHint.qml`

- `Rectangle {`: Over a canvas paused at second 0 whose layers are all particles that start empty: the black preview is the start of the scene, not a failure. Goes away with Play or once the playhead moves.

### `apps/reiwand-app/qml/SceneStatesCheck.qml`

- `function timeRow() {`: The time row at the foot of the canvas: live or paused, a new seed for the preview only, a capture and the time the canvas sees.

### `apps/reiwand-app/qml/SceneStatus.qml`

- `Rectangle {`: The status bar under the workbench: whether the scene is saved, its problems, how the preview is seen, the canvas size with the layout in use and, on the right, the keys of the focused panel.
- `readonly property var size: area.stage?.canvas.size ?? null`: A package that is not a scene has no canvas: its kind stands in for the canvas size.
- `function keysOf(unit, curvesShow) {`: Curves has its point keys only while it shows keyframes; over life, falloff and smoothing it has the keys of any panel.
- `Binding {`: The whole editor, a scene's or a package's, is drawn at the workbench's density while it is in view; publishing, drawn over it, keeps the app's sizes.
- `Binding {`: Controls and labels with no size of their own follow the editor's density too.

### `apps/reiwand-app/qml/SceneSwarmBar.qml`

- `RowLayout {`: In the canvas bar, while a particle system or a particles layer is chosen: which of its handles the canvas draws, each a word that turns them on and off.

### `apps/reiwand-app/qml/SceneSwarmShowCheck.qml`

- `QtObject {`: The canvas bar names the handles of a chosen particle system and turns each kind off and on.

### `apps/reiwand-app/qml/SceneSwarmTree.qml`

- `QQC2.ScrollView {`: The Particles panel: the scene's particle systems, as the systems list has them (make, copy, rename, remove), and under the system in hand its parts in order (its settings, each emitter, how particles start, each force, each collider, the look, the control points and the child systems), then the layers that draw it. Choosing a part or a layer shows it in the Inspector, as choosing a layer does.
- `readonly property var parts: {`: [label, pointer under the system, depth]
- `readonly property var users: {`: The particle layers that draw the system in hand.
- `Layout.preferredWidth: 0`: The panel sets the width of the bar, never the bar that of the panel.

### `apps/reiwand-app/qml/SceneSwarmTreeBar.qml`

- `RowLayout {`: The bar of the Particles panel: a new system, a new part of the system in hand (an emitter, a force, a collider or a control point, which then opens in the Inspector) and the preview from its start.
- `readonly property bool narrow: width < Look.smallPanel * 0.7`: The words go where the three of them do not fit beside each other.
- `readonly property var modules: [[App.tr("Add an emitter"), "emitters",`: [name, list under the system, what the action adds]

### `apps/reiwand-app/qml/SceneSwarmTreeCheck.qml`

- `QtObject {`: The bar of the Particles panel: "+ Module" adds a part to the system in hand and opens it in the Inspector, "+ System" adds a system and opens it, and the panel lists the layers that draw the system.

### `apps/reiwand-app/qml/SceneTabMenu.qml`

- `text: menu ? modelData.panels.map(unit => menu.area.title(unit)).join(`: Its menu goes first when the tab leaves the workbench (detached, closed).

### `apps/reiwand-app/qml/SceneTextPasteCheck.qml`

- `QtObject {`: Pasting a megabyte with no space into the text of a text layer: it is pasted and applied within seconds (wrapping it at word boundaries froze the window for half a minute), text with words still wraps between them, and the field takes Ctrl+V before any window shortcut.
- `const id = JSON.parse(page.editor.value("/scene/layers/" + at + "/id")`: a megabyte step can trim the history, so the layer is removed, not undone

### `apps/reiwand-app/qml/SceneTexts.qml`

- `readonly property real line: texts.lines ? lines.baselineOffset : text`: Where the first line of the shown field sits.
- `QQC2.Label {`: The language makes a column of its own and, like the remove button, sits on the middle of the first line of the field, whatever the field's height.

### `apps/reiwand-app/qml/SceneTextsPanel.qml`

- `Rectangle {`: The Texts and languages panel: the base language and every text of the package that is shown to people (title, description, notes of the version, the package's own strings), each with its translations.

### `apps/reiwand-app/qml/SceneTimeHeadKeys.qml`

- `RowLayout {`: Key and Trigger in the timeline's header. Key adds a key at the playhead to the chosen track, with the value it has there. Trigger adds an event at the playhead to a timeline, named event_1, event_2…, which other parts of the scene can start with ("event:<name>").
- `function value(pointer) {`: The value a track has at the playhead, as the inspector shows it.

### `apps/reiwand-app/qml/SceneTimeLanes.qml`

- `ColumnLayout {`: The lanes of the timeline that hold no keys: each sound layer with the waveform of its sounds, one after the other from where it starts, and the events of every timeline as marks at their second. A click on a mark takes the playhead there.

### `apps/reiwand-app/qml/SceneTimeLanesCheck.qml`

- `QtObject {`: The timeline's header Key and Trigger, and its lane of events: Key keys the chosen track at the playhead with the value it has there, Trigger adds an event there, and the lane marks it.

### `apps/reiwand-app/qml/SceneTimeRuler.qml`

- `Item {`: The ruler over the lanes of the timeline: a tick every half second, the seconds written every second, and the playhead; a click or a drag on it moves the playhead.

### `apps/reiwand-app/qml/SceneTimeSound.qml`

- `RowLayout {`: The lane of a sound layer in the timeline: its name, what starts it and the waveform of its sounds one after the other from 0 s.

### `apps/reiwand-app/qml/SceneTimeTrack.qml`

- `RowLayout {`: One animated value in the timeline: its name, the line that drives it and its lane of keys.

### `apps/reiwand-app/qml/SceneTimeline.qml`

- `ListView {`: One group of lanes per layer, under its name, as in a video editor.
- `Item {`: With neither the list nor its empty message, what shows stays at the top of a tall panel.

### `apps/reiwand-app/qml/SceneTimes.qml`

- `readonly property var sources: clipped ? SceneGraphSources.rows(clips.`: What the curve editor draws: the keys of the line in view, those of the chosen value's layer or row first.

### `apps/reiwand-app/qml/SceneTonesCheck.qml`

- `QtObject {`: The editor's tones: the light theme puts ink on paper and swaps the deep tones, and turning it off gives the dark set back.

### `apps/reiwand-app/qml/SceneTop.qml`

- `readonly property real saving: saveNow.visible ? saveNow.implicitWidth`: The room Save now takes while it is shown; the words are measured without it.
- `readonly property real undoWords: folded ? 0 : undoText.advanceWidth +`: Short of room the bar gives up, in turn, the words of Undo and Redo, the names of the layouts not in use and the words of the buttons on the right. Undo and Redo are not on a folded bar, so their words free no room there.

### `apps/reiwand-app/qml/SceneTopKeys.qml`

- `Item {`: The keys of the editor's top bar: Ctrl+Z, Ctrl+Shift+Z and Ctrl+S. They work in every window of the editor, the windows panels are detached into as well.

### `apps/reiwand-app/qml/SceneTransitions.qml`

- `rightPadding: note.implicitWidth + Look.e3 * 2`: The name ends before the note on the right, elided if the panel is narrow.

### `apps/reiwand-app/qml/SceneTrial.qml`

- `Rectangle {`: While the workbench has the Inputs panel, the simulated player is there.

### `apps/reiwand-app/qml/SceneTry.qml`

- `readonly property bool keyTarget: presets.length === 0 && fields.lengt`: With nothing to try, the panel itself takes the keyboard (F6, Tab) and reads why.

### `apps/reiwand-app/qml/SceneTypeCheck.qml`

- `QtObject {`: The type of the workbench: in every factory layout each panel is brought into view, and no words in sight inside it are larger than its tab's (13 px), so the window's title stays the largest text and a panel's title is not outdone by what it holds. The canvas draws the scene's own type.
- `function large(item) {`: The first item in sight whose words are too large, or null.

### `apps/reiwand-app/qml/SceneView.qml`

- `QtObject {`: What the workbench shows that is not saved: the panel enlarged to the whole workbench (F11), the panels in windows of their own, and the sides folded into rails when the canvas would go below its floor, with the panel of a rail unfolded over the workbench. Only the size of each window is kept (`editor.conf`, `[windows] sizes`), for the next time the same panels are detached.
- `property var windows: []`: Each window holds one panel or a whole group, with the panel it shows.
- `property bool folds: true`: Checks that move every panel everywhere turn folding off; the rails have a check of their own.
- `readonly property var rails: railsOf(drawn)`: The sides that fold, one at a time, while the canvas would have less than the room it wants with every side at its floor: first the way it is short (the narrowest side across, the foot down), then any other. Only the size of the window folds a side, never a dragged edge.
- `function remember(units, size) {`: The size of the window of `units`, kept for this session and, outside the checks, the next.
- `function attach(unit, size) {`: One panel goes back to the workbench; its window closes once it holds none.
- `function adjust(groups) {`: The groups as drawn: only the enlarged panel, or each rail in place of its folded side and the unfolded panel over the workbench, next to its rail.
- `function edges(found) {`: The edges beside a rail do not move.

### `apps/reiwand-app/qml/SceneViewCheck.qml`

- `QtObject {`: What the workbench shows without saving it: F11 enlarges a panel and gives it back, a panel or a whole group goes to a window and returns, and a small window folds the sides into rails while the canvas has less than the room it wants: on 1366 × 768 the left side and the foot, never 1600 × 900.

### `apps/reiwand-app/qml/SceneWindow.qml`

- `Window {`: A panel or a whole group detached into a window of its own: the same panels, as tabs when there are several, with "Return to the workbench". Closing the window returns them too; its size is kept for the next time the same panels are detached, also after the app is closed. On Wayland the desktop chooses where it appears.
- `function back() {`: The panels leave the window before it closes, so they are not destroyed with it.
- `function keepOn() {`: A window that a screen change left off every screen (a screen removed or made smaller) comes back, whole, on the screen of the editor.
- `Timer {`: The size is kept a moment after it settles, so closing the app with the window open keeps it.

### `apps/reiwand-app/qml/SceneWindowMenuCheck.qml`

- `QtObject {`: The Window menu reached with the keys, as a person reaches it: from a panel, Alt takes the keyboard to the menus, the arrows go to Window and open it, and Enter chooses. "Detach into a window", "Maximize" and "Next panel" then act on the panel that had the keyboard before.
- `function openWindow(unit) {`: Alt from the panel of `unit`, then Right to Window, Down to open it.
- `function choose(popup, text) {`: Down until the entry named `text` is current, then Enter.
- `const big = popup.options.find(option => option.text === App.tr("Maxim`: The key shows once, beside the name, not in it as well.

### `apps/reiwand-app/qml/ScrollColumn.qml`

- `readonly property var bar: view.QQC2.ScrollBar.vertical`: A scroll bar drawn over the content (some styles do) keeps the rows from running under it. Its room stays whether it shows or not: following it would change the width, the wrapping and so the height, and with it whether it shows.

### `apps/reiwand-app/qml/SettingsLock.qml`

- `function words(own, first, desktop) {`: first: what follows (the desktop, or every screen); a single screen under a choice for every screen can also keep its desktop

### `apps/reiwand-app/qml/SettingsSearch.qml`

- `onAccepted: {`: Enter goes to the first setting found, as the bar says; Down only moves to the results.
- `Component.onCompleted: owner.unsearch = () => {`: Esc on the page with a search typed (a result has the focus) clears it and comes back here.

### `apps/reiwand-app/qml/SettingsTabsCheck.qml`

- `page.found.enter();`: Esc clears the search from a result too, once the search field is on the page.

### `apps/reiwand-app/qml/SmallPanel.qml`

- `before = opener ? null : (parent ?? body).Window.activeFocusItem;`: Without an opener, the focus goes back to what had it before the panel opened.

### `apps/reiwand-app/qml/SoundPicker.qml`

- `Binding on value {`: While it is held, or what it sent is still on its way back, a reload of the item does not move it under the pointer.

### `apps/reiwand-app/qml/SourceKindCards.qml`

- `property bool compact: false`: lower cards and tighter gaps, for when the full stack does not fit (natural is its full height)

### `apps/reiwand-app/qml/SourcePlugins.qml`

- `Timer {`: the file dialog gives the focus back to its row when its closing ends, which can come after the daemon's answer: the panel opens once that is over, so it keeps the keys

### `apps/reiwand-app/qml/SourceSettingRows.qml`

- `Repeater {`: the settings of a provider plugin, prefilled with its own values, when a source of it is added

### `apps/reiwand-app/qml/Wheel.qml`

- `WheelHandler {`: The mouse wheel over a row of covers: one notch (120) moves to the next or the previous cover. Fine wheels and touchpads send smaller steps; they add up until they make a notch. Under Wayland a plain mouse wheel can arrive marked as a touchpad: the handler takes both.

### `apps/reiwand-app/qml/WorkFrame.qml`

- `Layout.preferredWidth: 0`: The page's own bar takes the room that is left and gives up words in it.

### `apps/reiwand-app/qml/facade/BenchWords.qml`

- `QtObject {`: The names and icons of the editor workbench: its panels and the layouts it comes with.

### `apps/reiwand-app/qml/facade/DeskLook.qml`

- `QtObject {`: Measures of the editor workbench frame: its top bar, tab strips and status bar, denser than the rest of the app (rows of 28 to 30 px and 13.5 px type).
- `readonly property color ground: Look.light ? "#e4e4e2" : "#0f1012"`: Around the canvas the editor stays neutral, whatever the tones of the scene.

### `apps/reiwand-app/qml/facade/EditorLight.qml`

- `QtObject {`: The editor's own theme, dark or light: one preference for the whole app, so the editor's View menu and Settings show and change the same one.

### `apps/reiwand-app/qml/facade/Look.qml`

- `property bool light: false`: the editor's light theme: ink text, the deep tones on paper
- `property bool desk: false`: The editor (scene or package page, turned on by its status bar while in view) is denser: rows of 26 to 30 px, 13 px type and nothing in a panel above its tab; the window's title is largest.

### `apps/reiwand-app/qml/facade/SceneFocus.qml`

- `property Item group: null`: The group of the workbench that has the keyboard, or had it last. Only there is the item chosen lit; the other groups keep it marked (the focus rule).
- `function lit(item) {`: Whether a chosen item is lit: true unless it sits in a group other than the one in focus.

### `apps/reiwand-app/qml/facade/SceneLook.qml`

- `property int seed: 0`: A seed for the preview only, so "New seed" shows other random values without changing the scene; 0 keeps the seed of the scene.
- `property int timeOfDay: -1`: The time of day the preview sees, in seconds from midnight; -1 for the clock of the computer.
- `readonly property var drawn: [App.tr("half size"), App.tr("60 to 75 %`: xgettext:no-c-format

### `apps/reiwand-app/qml/facade/SceneScriptFault.qml`

- `QtObject {`: The error a script of the preview stopped with (from the daemon's state of the preview), shared by Problems, its count in the status bar and in the tab, and Console: where it happened and the problems it adds to those of the scene.
- `function count(page) {`: The problems of the scene and the script error, if there is one.
- `function open(page, error) {`: Opens the script at the line of the error in Code.

### `apps/reiwand-app/qml/facade/SceneSwarmShow.qml`

- `QtObject {`: Which handles of the chosen particle system the canvas draws: the emitters, the forces (pulls, swirls and keeps), the control points and the colliders. All are drawn until the author hides some from the canvas bar; the choice lasts while the app runs and is not saved.

### `apps/reiwand-app/src/app.rs`

- `async fn hand_off(conn: &Connection, uris: &[String], page: Option<&st`: Gives the request to the window already open. When that one is quitting and cannot take it, this one waits for it to leave (up to 5 s) and opens in its place: `None` means it is now the app.

### `apps/reiwand-app/src/asking.rs`

- `pub struct Asking {`: The one request for covers that may be under way, the rows seen while it was, and how many requests in a row failed.
- `pub retry: Option<std::time::Duration>,`: After a failed request, when to ask again by itself: 1, 2, 4… seconds, at most 30, so the covers come once the library answers again without the shelf being moved.
- `pub fn request(&mut self, first: usize, last: usize) -> Option<Vec<Str`: The covers to request for the rows shown, or nothing while a request is under way (the rows are then asked when it answers).
- `pub fn answered(&mut self, found: Option<HashMap<String, String>>) ->`: Takes the answer of a request: `None` when it failed, so its covers are asked again.

### `apps/reiwand-app/src/benchcanvas.rs`

- `pub fn shift(root: &Node, side: Side) -> Option<Node> {`: The canvas moves by trading places with what is next to it the way it goes, at the nearest split of that way where it is not already at the end; its column (the timeline under it) and its share go with it. It never joins a group.

### `apps/reiwand-app/src/benchdesk.rs`

- `pub enum Chosen {`: The layout in use: one of the six the editor comes with, or one the author saved by its name.
- `pub struct Own {`: A layout the author saved: its name, the tree it was saved with (what "Reset" goes back to) and the tree as it is now.
- `pub struct Desk {`: Every layout of the editor and the one in use.
- `pub type Trees = fn(Kit) -> Node;`: The trees a set of layouts comes with: a scene's (`factory`) or a package's (`full`).
- `pub fn usual(&self) -> Node {`: The tree the layout in use goes back to with "Reset this layout".
- `pub fn usual_in(&self, trees: Trees) -> Node {`: The same, for a set of layouts that comes with `trees`.
- `pub fn keyed(&self, number: usize) -> Option<Chosen> {`: The layout under a key: Ctrl+1 to Ctrl+6 the six of the editor, Ctrl+7 to Ctrl+9 the first three of the author's.
- `pub fn fault(&self) -> Option<(String, String)> {`: The first place that breaks a rule, as a path inside `content`, and the rule it breaks.

### `apps/reiwand-app/src/benchdeskown.rs`

- `impl Desk {`: The layouts the author saves by a name: saving, renaming and removing one.
- `pub fn name_fault(&self, name: &str, except: Option<usize>) -> Option<`: Why `name` cannot name a layout of the author (`except` is the one being renamed), if it cannot.

### `apps/reiwand-app/src/benchdeskqt.rs`

- `type Layouts = super::LayoutsRust;`: The layouts of the editor (`benchdesk::Desk`), passed to and from QML as JSON text.
- `place: QString,`: Whose layouts these are: empty for a scene, the kind of a package that is not one.
- `fn trees(&self) -> Trees {`: The trees these layouts come with: a package page that is not a scene keeps every panel it has in view; a scene starts from the trees of the design.

### `apps/reiwand-app/src/benchfactory.rs`

- `pub fn factory(kit: Kit) -> Node {`: The tree a scene's layout comes with: only the panels its kind of work uses, as the design draws them; every other panel starts closed and Window opens it. The shares are those of a 1920 x 1008 workbench, in pixels.

### `apps/reiwand-app/src/benchfull.rs`

- `pub fn full(kit: Kit) -> Node {`: Each layout with every panel placed: the trees a package page that is not a scene comes with (each without the panels of a scene), and where Window brings back a panel that the layout in use does not hold. The shares are those of a 1920 x 1008 workbench, in pixels.

### `apps/reiwand-app/src/benchkits.rs`

- `pub enum Kit {`: The six layouts the editor comes with, in the order of the top bar and of Ctrl+1 to Ctrl+6.
- `pub fn opening(kind: &str, fresh: bool) -> Option<Kit> {`: The layout a scene opens in: a scene just made opens in Scene; a package of another kind (web, image, video or preset) opens in Wallpaper; any other keeps the layout chosen last.
- `pub struct View {`: A workbench as it is now: its tree and the panels closed in it.
- `pub struct Factory {`: The six layouts the editor comes with, each with the author's changes.

### `apps/reiwand-app/src/benchmend.rs`

- `pub fn mend(value: &Value) -> Option<(Desk, Vec<(bool, String)>)> {`: The layouts of a file that does not read whole, each read on its own: one that is broken goes back to how it comes (or, for one of the author's, is left out) and the others are kept. None when the file is not a set of layouts at all; else the desk and what was lost, each name with whether it is one of the author's.
- `pub fn told(file: &str, lost: &[(bool, String)]) -> String {`: What the editor says of a file it mended.

### `apps/reiwand-app/src/benchplace.rs`

- `pub fn reopen(root: &Node, usual: &Node, panel: Panel) -> Option<Node>`: Opens a closed panel again in the place `usual` (the tree its layout resets to) gives it, or the place of the Scene layout when `usual` has it closed too.

### `apps/reiwand-app/src/benchplan.rs`

- `pub struct Plan {`: One group of a layout drawn in its blueprint: a box in whole pixels of the drawing, and whether it holds the canvas (drawn filled).
- `pub fn blueprint(root: &Node, width: i32, height: i32) -> Vec<Plan> {`: The blueprint of a layout: the boxes of its groups in a drawing of `width` x `height` pixels, from the shares of the tree alone (no floors), so the same tree always gives the same drawing. Each box is cut on whole pixels from the running sum of the shares, so the boxes tile the drawing with no gap and no overlap, and a group never gets less than one pixel each way.

### `apps/reiwand-app/src/benchqt.rs`

- `pub fn without(&self, root: &QString, panel: &QString) -> QString {`: The tree drawn while a panel is in a window of its own, the canvas too; never saved.

### `apps/reiwand-app/src/benchsize.rs`

- `pub rails: Vec<Rail>,`: The sides folded into rails: the node that holds exactly the panels of one takes `rail_width` along the split of its `dir` (a side across a row, the foot down a column), and the edge beside it does not move.
- `fn fixed(&self, node: &Node, dir: Dir) -> Option<f64> {`: A side folded into a rail keeps its strip even when its panel has a fixed height.

### `apps/reiwand-app/src/benchstore.rs`

- `Mended(Box<Desk>, String),`: Read in part: the layouts that could not be read went back to how they come.
- `pub fn file_for(place: &str) -> PathBuf {`: The file of a page's layouts: a scene's in `workbench.json`; a package of another kind (web, image, video, preset) in its own, `workbench-<kind>.json`, so its arrangement never takes the place of the scene's. A place that is not a word of small letters is the scene's.
- `fn mended(file: &str, text: &str) -> Option<Loaded> {`: A file of this format that does not read whole, read layout by layout.

### `apps/reiwand-app/src/checkpick.rs`

- Module: Which check units a `--check` walk runs: `reiwand-app --check PATTERN…` runs only the units whose name matches one of the patterns (`*` for any run of characters, `?` for one), and `--check --list` names the units the walk reaches without running them. With neither, every unit runs, as the full walk always did. The choice reaches the check processes in `ONLY`.
- `pub fn parse(args: &[String]) -> Result<(Vec<String>, bool), String> {`: What the arguments after `--check` ask for: the patterns, and whether to only list.
- `pub fn only(patterns: &[String], list: bool) -> Option<String> {`: The value of `ONLY` for the check processes: the patterns, or `LIST` alone to run none.
- `pub fn allowed(unit: &str) -> bool {`: Whether this process may run `unit`: always without a choice; when listing, never (the unit is named instead); else when a pattern matches it.

### `apps/reiwand-app/src/crowdthumbs.rs`

- `async fn make(path: String) {`: Like the daemon for items whose size is already known: only the thumbnail signal, no library change.

### `apps/reiwand-app/src/depthview.rs`

- `fn parsed(text: &str) -> Result<Depth, String> {`: The depth block of the edit, or `null` for a picture without one, which uses the defaults.

### `apps/reiwand-app/src/grid.rs`

- `self.sent.clear();`: Covers that arrive while their rows are gone are dropped, so a row that comes back is asked again.

### `apps/reiwand-app/src/scene.rs`

- `pub replaced: Vec<String>,`: Streams replaced by a newer one, let go once the canvas shows the newer one.

### `apps/reiwand-app/src/scenedoc.rs`

- `pub(crate) fn heard(document: &Value, on: bool) -> String {`: The service keeps the stream of the canvas silent unless the document asks to be heard.

### `apps/reiwand-app/src/scenestream.rs`

- Module: The stream of the canvas: the editor asks the service for a picture of the shown size, and asks again when the service did not answer.
- `let (old, qt) = (self.output.to_string(), self.qt_thread());`: The stream shown goes on until the canvas has the new one, so its consumer never sees its node taken away while it reads it, and the canvas shows no gap.
- `Ok(_) if editor.output.to_string() != asked => {`: A newer stream was asked for meanwhile (the canvas changed size twice in a row): this one no longer gets the scene, so the daemon can let it go.
- `Err(_) if editor.output.to_string() != asked => {}`: An older stream that a newer one replaced is refused as removed: not an error of this canvas.
- `Err(e) => {`: The service may not answer yet (it starts after the app, or restarts): ask again shortly.
- `pub fn restream(mut self: Pin<&mut Self>) {`: A new stream of the same size, for a canvas whose stream never gave a picture.
- `fn let_go(self: Pin<&mut Self>) {`: Lets the replaced streams go, after the canvas was handed the new one (it connects to it on the same turn of the event loop, so the release reaches the service after that).
- `fn clear_stream_error(mut self: Pin<&mut Self>) {`: The failure of an earlier stream is gone once a stream comes: the canvas shows it again.

### `apps/reiwand-app/src/shards.rs`

- `if std::env::var_os(crate::checkpick::ONLY).is_some() {`: Alone, a process runs every unit it may; a chosen walk still counts them.
- `pub fn listed(&self) -> &BTreeSet<String> {`: The units a `--check --list` walk reached, by name.

### `apps/reiwand-app/src/tests/asking.rs`

- Module: Requests for covers against a library that answers late, fails and sends covers on its own, while searches replace the rows: in any order, the covers of the rows shown all arrive once the library is healthy again, without the shelf being moved.
- `fn visible(&mut self) {`: What the app does when the rows shown change (`ItemModel::visible`).
- `fn answer(&mut self, asked: Vec<String>, dice: &mut Dice, healthy: boo`: The library answers: covers it has now, the others later as `Thumb` events; or it fails.
- `let searches: Vec<Vec<String>> = (0..3)`: A few searches typed and taken back ("s", "sd", "s"…): the same rows go and come back.

### `apps/reiwand-app/src/tests/benchkit.rs`

- `pub fn factory() -> crate::bench::Node {`: The tree the operations on a workbench are tested on: the editor's first layout of three columns, kept here so the tests do not follow the layouts the editor comes with.

### `apps/reiwand-app/src/tests/benchmended.rs`

- `fn an_odd_value_anywhere_is_read_mended_or_refused() {`: Every value of a saved file replaced by something odd, and the file cut short: each read ends with the layouts kept, mended or refused, and never stops the program.

### `apps/reiwand-app/src/tests/named.rs`

- `fn unnamed(text: &str) -> Vec<usize> {`: The buttons of a QML file that show an icon and carry no name: no `text`, `Accessible.name` or `action` among their own properties. A screen reader would read them as "button".

### `apps/reiwand-app/src/tones.rs`

- `pub fn light_for_path(path: &str) -> String {`: The light set of the same picture (the editor's light theme): paper surfaces, ink text.

### `apps/reiwand-app/src/updater.rs`

- `pub fn self_updating(&self) -> bool {`: Whether this copy is the AppImage's, which installs new versions itself (`update.sh` sits next to the `bin/` folder of its programs); packages update through their own manager.

## Rows, pages and the tray (why some code is shaped as it is)

- `LeftOut.qml`: Both scales are told from 1 to 4, so the weakest card is not “0”.
- `ListRowPick.qml`: The options of a choice row, in sight once the row is opened. Moving through them applies nothing; choosing one does.
- `ListRowReasons.qml`: The reasons of a row's turned-off words, written beside the row on a page with room.
- `ListRowValue.qml`: On the lit row an empty field still reads as a box to write in.
- `NowTask.qml`: A failure is said once: when its page is left, it stays down on the next one.
- `OutputAbout.qml`: A line of the foot, on the left edge of the rows' text and with the spacing of their notes. How the scene is shown, in one line of words; its numbers wait under Details.
- `OutputPickers.qml`: With one screen the setting of every screen, in Advanced, is the only one.
- `OutputSwatch.qml`: The color itself, just before the words of a row's value. A wide chip of the colour, so a dark one is not read as an empty box or a radio button.
- `PlaylistRule.qml`: The length of the transition: null follows the screen, a number is the list's own. Groups of the More level: a title before the first rule of each, and a line for the rules that need one. Opening the days brings all seven into view, Sunday included. The list's own length, with the same slider as the screens. Waits for the seven rows to take their room before scrolling to the last.
- `SettingsDepth.qml`: A size in megabytes written the way this language writes numbers.
- `SettingsFade.qml`: Rows that scroll past the top or bottom edge fade out instead of being cut through a line of letters. The box that is faded, a sibling of this item: the Flickable itself or the ScrollView around it.
- `SettingsLayoutRules.qml`: Its switches change the layout at once: the page and its keys wait under a veil until it closes.
- `SettingsLayouts.qml`: Kept on one line where it fits, so no word of it is left alone on the next. In use on its own line, the conditions whole on the next. The layout in use offers no Use it: there is nothing to do with it.
- `SettingsScreens.qml`: Its own group; a title would only repeat the one row it holds.
- `SettingsMachineRows.qml`: The rows of the page of one screen, found by the search under the Screens tab.
- `SettingsWords.qml`: A color by its name when it has a plain one, else its hex code. What the search shows of a row: its name, its value, its explanation and whether it is off.
- `Favorite.qml`: The heart of a screen row: adds its wallpaper to the favorites or takes it out.
- `ScreenRow.qml`: Beside the words with one screen; under them with several, so a name has the width of the row.
