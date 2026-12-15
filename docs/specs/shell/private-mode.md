# Private mode, Name of the screens, Now block, Lists and Third-party licenses

On this page: private mode, name of the screens, now block, lists, third-party licenses.

## Private mode

- A switch in Settings › Device, the first row: "Private mode", with the help "Cuts the whole network:
  sources and repositories are not updated, covers are not downloaded, web wallpapers only load files
  from this computer and your server and your phone are not contacted." Off by default; it is stored
  in `network.private` (of each computer, never synchronized) and the service reads it on startup,
  before any network task.
- When on, the program sends nothing to any network and looks up no name: every network client of
  the service, of `reiwand-ctl` and of the app is born at a single gate (`reiwand_core::net`) that
  refuses before resolving a name or connecting, with the phrase "private mode is on: the network is
  cut…". It cuts sources, repositories and their downloads, covers from the internet, the sign-in of
  accounts, OpenRGB (even if it is on this computer, because it speaks over TCP), model downloads and
  publishing. Web wallpapers are reloaded without the network they had been allowed and their process
  runs without network. What is already on the computer stays the same: library, bundled examples,
  local-file repositories, scenes, videos and local web wallpapers.
- Explore, Sources, Account and Repositories show at the top a single calm line "Private mode: the
  network is cut." with the "Turn off" button beside it, and their network buttons stay disabled.
  There is no dialog or error in coral: it is a state the person chose. The line and the button are
  reached with Tab and respond to Enter.
- Terminal: `reiwand-ctl private on|off|status`; `SetPrivateMode` and the `PrivateMode` property in
  `dbus.md`. A network command of `reiwand-ctl` with the mode on fails with the same phrase and a
  non-zero code.
- Limit: an exchange that was already in progress when it was turned on finishes, and a connection
  left open with a server may carry one more request for at most 15 seconds. Opening a link in the
  browser, which asks for confirmation, keeps working: another program does it.

## Name of the screens

A single function of the window (`App.screen`) and its twin in the tray (`Daemon.screen`) give the
name the person sees: the own panel of a laptop (eDP, LVDS, DSI connectors) is "Laptop"; any other is
"Monitor", numbered in a stable order by connector name when there are several ("Monitor 1",
"Monitor 2"). They are used by the first-start notice and its "Apply to…" menu, the mark of the cover
set, the main button of the card, the strip of screens, Settings › Screens (which leaves the
connector as secondary text), the tray and the editor's question "on which screen". The terminal keeps
using connector names.

## Now block

At the top right of the title screens is what is on as wallpaper on the chosen screen:

- With one screen it says "On your desktop"; with several it shows a strip with the thumbnail of each
  one and its name, and choosing one changes the screen of the page (`target`) or of the block.
- Title of the wallpaper, its type and who provides it; "Set a moment ago" for a minute after changing
  it with the window visible.
- Rows, the same on every page, nothing beside a row. If the screen is rotating a list: a button alone
  in its row, "List "Evening" · 7 min" (read in full as "Rotating on your desktop: the list "Evening"
  · next in 7 min"; a press opens the list in Lists). Playback: Previous, pause or resume, Next and
  "Stop the list" (the three list buttons turned off without a list, with the reason in their tooltip), then the master volume with mute (only
  if the wallpaper has sound). Every volume slider (this one, Settings › Screens, the sound of a
  wallpaper, the editor's package volume, a scene's own volume and the tray) owns the value it sent:
  one call at a time, the newest value sent when it ends, the service's value ignored until it
  matches the last one sent or three seconds pass with no traffic, and late echoes of values sent
  before it are ignored too. The wallpaper: favorite, fit and filter of that screen and "Options ›",
  which opens the Library with the same options as the shelf for the wallpaper of that screen
  (hidden while they are open). The clock updates once a minute and only with the window visible.
  "Stop the list" stops the rotation and offers Undo in the notice; with the `resume` rule it
  returns to the same wallpaper.
- If the wallpaper of a screen asks for permissions not answered yet: a row of its own under the
  groups, "“name” asks for:" with chips and *Allow*, *Without this*, *Details* (see the permission
  question in `library/see-all.md`).
- Setting a wallpaper by hand on a screen that rotates warns "The rotation of "Evening" stopped
  because you set "Northern lights"." with Resume.
- Jobs in progress ("Making the thumbnails: 9 of 12") with Cancel, and failed ones with their reason.
- The reason for a pause is not shown: it goes only to the terminal. A heavy scene is never still
  for its cost, so no line says so.
- Without any wallpaper set: "On your desktop", "You have no wallpapers yet", "Choose where to start:
  the first thing that enters your library becomes your wallpaper." and the note of the example
  image, without controls. If the library already has wallpapers, the title says "You have not set
  any wallpaper yet" and the sentence "Choose one in your library to put it on your desktop.".
- In the Library and in Lists, which use the low band, the block goes whole. It is only shortened
  (without strip, without type line and without jobs) on a page that puts its own block above the
  band. In a short window the band moves to the column and the block stays on top, whole.
- Jobs in progress and failed ones go in lines under the block. A task that is retried (the sync of
  a source without network, for example) shows a single line: that of its last attempt; the earlier
  failure disappears as soon as the task runs again.

## Lists

The lists page uses the low band: filter All and Running (each word with its number), "New
list…" and a shelf of covers made with four thumbnails of the list. The card says how many
wallpapers it has, how often it changes and whether it is "stopped" or "rotating", with "Start" (or
"… on" the chosen screen) or, for a list that already rotates there, "Stop the list" (the stop
icon of the header; it stops it there and the notice offers "Resume"), Enter for the same, and
"Edit ›". A list with no wallpapers has, in place of the thumbnails, the `TileGlyph` with the icon
`images`, and the note "Empty"; its "Start" is off and not accented, with the words "Add wallpapers
first" in place of the Enter key, and Enter opens the list's page instead. Going back from a list to the shelf lights that list's cover. Without lists it shows "You have no lists yet" with the path
from the library (the only "New list…" is the button of the bar) and says that Favorites is not a
list.

Edit opens the options skeleton with the path "Lists › Evening": Name, "Changes every" (10 min, 30
min, 1 h, Every day or "Other…", which admits seconds, minutes or hours), Screen (with several), "Order"
(under "Changes every"), the wallpapers with Remove, "Add wallpapers…" and "Add the pictures of a
folder, once…" (on the page when "Chosen by hand" is the only source), "Rules and history" (search,
the other rules and the history; its first shown row is lit when it opens) and "Remove the list",
which offers "Remove" as coral words, not a caret. The first row is "Rotation": while the list runs
it says "Changes in N min" and offers the word "Stop the list" (the same as in the header; its
notice offers "Undo"); when stopped it offers "Start", never in a menu of the page, and for a list
with no wallpapers "Start" is off and the row says "Add wallpapers first". Esc from "Rules and
history" gives the focus back to its row; "Edit…" of a library source opens its panel attached to the row's "More" and gives the focus to the panel, and Esc there closes it and lights the source again. Removing a list offers
Undo in the notice, which creates it again with its wallpapers and its rules.

"New list…" makes the list at once, named "New list" or "New list N" with the first number not in
use (a list made from a library search takes that search), and opens its page with the focus in the
name and the name chosen; the sources are chosen on the list's page. While the list has no wallpapers and no source but "Chosen by
hand", the page shows the Empty pattern in place of "What it shows" and the wallpapers: "This list is
empty", "Add wallpapers…" as the main button and "Add a source" as words, which opens the menu of
"Add" attached to it. "What it shows", after Screen, lists the sources of the list
(`Playlist.sources`), up to 8, each as a row of the list's column (no border, `Look.radius`, High
night on hover): an icon by kind, its name (the provider id, "From your library", the folder name or
"Chosen by hand") and a line with its chips and its number of wallpapers. A folder shows only its
name; the path is in the tooltip and in the accessible description. At the right, in one column for
every source, "‹ Weight N · P % ›" (P is its weight over the weights of the sources that have
wallpapers), never cut, whose carets change the weight from 1 to 10, then "More ▾". A list of one
source shows no weight and its row ignores Left and Right (`weighable`). "More" opens a
menu attached to it with only what applies: "Edit…" (a library source), "Move up", "Move down" and
"Remove" (with more than one source). A source with nothing to show says, under its line, with the
amber warning icon and Mist text, "Nothing to show: its turns go to the other sources until it has
wallpapers." A source row takes the arrows like a `ListRow` (`Keyboard.arrow`): it lights with the
Frost ground when it has the focus, Up and Down go from row to row (from the row above "What it shows"
straight to the first source; "Add" has `skipsArrows` and is reached with Tab), Left and Right change
its weight, Enter or the menu key open "More", Delete removes it and Ctrl+Up and Ctrl+Down move it;
after a change of weight or place the list is read again and the same source keeps the focus.
"Add" (off at 8) opens a menu attached to the button: "Provider…"
(then the providers set up), "From my library…" (a panel with the shared FilterChips, Type, Tags and
Only, and how many match; it adds or saves the search), "Folder…" (a folder chooser) and "Chosen by
hand" (off when the list has one). Each change goes through `AddSource`, `SetSource`,
`RemoveSource` and `MoveSource`. "Remove" on a "Chosen by hand" source with wallpapers opens a menu
attached to "More", "Remove “Chosen by hand”": "Keep its wallpapers" (`RemoveSource`; they come back
with the source) or "Forget its N wallpapers" (`ForgetSource`), whose notice offers "Undo"
(`AddSource` with the same weight, `AddItems` with the uids it returned, `MoveSource` back to its
place). The hand-chosen entries are not a section of the page: "Edit…" in the "More" of the
"Chosen by hand" row opens them as a second level (`page.level === "hand"`, `PlaylistHandLevel`),
with the route "Playlists › name › Chosen by hand" ("Wallpapers" when it is the only source). Esc
goes back to the page with the focus on that row.

The level starts with a row that says how many there are and "Drag to change the order" ("Empty"
when there are none, followed by the Empty sentence "Nothing chosen by hand yet" with how to add
them; "Add wallpapers…" stays at the foot, so it is not offered twice); each
wallpaper brings its thumbnail, "on screen now" if it
is being shown and Remove, which shows only on the row under the pointer or with the keyboard focus
(it keeps its place while hidden; Delete removes the lit row, and the row says so to screen readers). In a manual list the order is changed by dragging the handle of the row
(it is dropped where it is wanted; when brought near the top or bottom edge the view scrolls by
itself, so it reaches far in a long list) or with Ctrl+Up and Ctrl+Down on the chosen wallpaper; the
chosen row keeps focus while moving. If the list changed meanwhile, the notice says so and loads it
again. A list with a search shows its wallpapers without handles or Remove. "Add the pictures of a folder, once…"
copies the wallpapers of the folder as they are now; following it so that new files come in by
themselves is a source, "Add › Folder…". Up to 500 wallpapers are shown.

With two or more wallpapers chosen by hand, a `Selection` line sits above them. With nothing chosen
it says "Ctrl+click, Shift or Space chooses several" and, apart at the right end of the line
(`Selection.end`, shown while `ending`), offers "Remove all" (`ClearEntries`, every entry, also past the 500 shown) as
quiet coral words with no icon. Ctrl+click or Space chooses a row (a round check over the corner
of its thumbnail, so nothing in the row moves, and a High night ground), Shift+click or Shift+Up/Down chooses the range from the last
row chosen, Ctrl+A chooses every row shown (the rows are cut by the hand count of the same reply that brings them, so a count from before an Undo never hides the last ones); while something is chosen a plain click toggles a row.
The line then says "N chosen" in body size (`Selection.size`, smaller than the row above it) with "Remove" (`RemoveEntries` with the positions and uids), "Choose
all" and "Stop choosing"; while something is chosen, Esc means only "Stop choosing": the keys at the
foot say so and the "Esc back" beside the path hides (`backHinted`); Delete on a chosen row removes the chosen ones. The Remove of a row
always removes only that row, chosen or not. After Delete (or Enter on the line's "Remove") the
focus goes to the row that takes the place of the first one removed, or to the last row. After "Undo" (Ctrl+Z or a click) the focus goes to the first wallpaper put back (the first row after "Remove all"). Nothing
is confirmed: the notice ("One wallpaper was removed from “…”." or "N wallpapers were removed from “…”.", the same for one row as for several) offers "Undo", which puts them back
in their places (`InsertEntries`) or, after "Remove all", in their order (`AddItems`). The choice is
dropped whenever the list is loaded again. The arrows move between the rows of the page and the
wallpapers and never stop on a button of that line (`Selection.skipsArrows`, `Keyboard.arrow`):
Down from "Chosen by hand" goes to the first wallpaper and Up from it goes back to the row. The
buttons of the line are reached with Tab or the pointer; "Remove all" and "Remove" answer Enter
(they own it: `ownsEnter` keeps the window from turning it into the Space they ignore) and a click, never Space, which on a row only chooses it.

More is built with rows: Search (empty is a manual list; with text it says how many wallpapers
match), "Make manual" in a list with a search (these two only for a list of one source), one row per rule of the list
(switch, choice or field depending on the rule; "Days" shows the seven days as chips under its row
and says "Every day" when none is on; "Change at" shows each time as a chip that removes it and a
field masked as HH:MM that adds one with Enter; "Transition length" is a choice of "Default" and
0 to 10 s in steps of 0.5 s, plus the value set elsewhere if it is off the steps; they keep the
values `SetRule` takes: day codes, `HH:MM` times and milliseconds, empty for none or the default;
the arrows skip the chips, which Tab reaches), History (a fold with what it showed recently, the
most recent first, and the screen when there are several) and "Remove the list". At the bottom the
keys Move around, Change and Back are seen.

## Third-party licenses

- `packaging/THIRD-PARTY-NOTICES` lists the Rust libraries that the daemon, the terminal, the
  application, the web helper and the server carry, with the text of each license and the copyright
  notices, plus the fonts, icons and models. `android/app/src/main/assets/third-party-notices.txt`
  does the same for the phone's library and the Android libraries.
- Both files come from `scripts/notices.py write`, which reads `Cargo.lock`, the local cargo registry
  (`--registry DIR` adds another) and `android/gradle/libs.versions.toml`. `scripts/notices.py check`
  compares the list of packages with `Cargo.lock` and fails if the file is stale; a `reiwand-ctl` test
  and the checks step of the *Tests* workflow (started by hand) run it.
- A package whose text is not in the local registry stays in the "Without a licence text" section of
  the file; today they are `basisu_wasm_libcxx` and `interpolate_name`.
- They are carried by the AppImage (root), the RPM (`%license`), the Flatpak
  (`/app/share/licenses/…`) and the server image (`/usr/share/licenses/reiwand-server/`).
- It is seen in the application in Settings, Advanced, "Licenses" (scrolling text; arrows, Page Up,
  Page Down, Home and End; Esc goes back), in `reiwand-ctl licenses`, in the "Open source licenses"
  page of the server (`/legal/licenses`) and on the phone, in "Licenses".
- The cards of online sources (and the phone's list of sources) say that the photos belong to their
  authors and are fine as a wallpaper, not for publishing; the notice for downloading the model and
  the engine on the phone says that it comes from a third party and that the store has not reviewed
  it.
- The texts of the fonts (OFL) and of the icons live next to them: `apps/reiwand-app/look/fonts/`,
  `apps/reiwand-app/look/icons/`, `apps/reiwand-server/assets/` and, for the phone, in `assets/`.
- `hum.wav` and `example.jpg` are generated by `scripts/example-assets.py` (a synthesized tone and an
  image drawn with code), so they belong to the project and carry the license of the examples.
