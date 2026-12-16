# Lists, the preview and the tray

Groups of wallpapers that take turns, the preview window for changing the wallpaper, and the
Plasma tray panel.

## Lists

What it is for: groups of wallpapers that take turns.

The screen has the "All" and "Running" filter, "New list…" and a shelf of covers with four
thumbnails.

The card says how many wallpapers it has, how often it changes and whether it is stopped or
rotating, with "Start" (or "Stop the list" for a list that is already rotating) and "Edit ›". The cover of a list with no wallpapers shows the pictures icon and
"Empty"; its "Start" is off, with "Add wallpapers first" beside it, and Enter opens its page.

### Edit

| Field | What it holds |
|-------|---------------|
| "Rotation" | "Start" or "Stop the list"; for a list with no wallpapers "Start" is off and the row says "Add wallpapers first". |
| Name | The name of the list. |
| "Changes every" | 10 min, 30 min, 1 h, Every day or "Other…". |
| "Order" | "In order" or "At random", under "Changes every". |
| Screen | The screen it runs on. |
| "What it shows" | Its sources, up to 8, one per row, with how many wallpapers each has and, at the right, "‹ Weight N ›" over "P % of the changes": the arrows change the weight and P is its share of the changes; with only one source there is no weight to show. A folder shows its name; hold the pointer over it to see where it is. "More" has "Edit…", "Move up", "Move down" and "Remove". Removing "Chosen by hand" with wallpapers asks, attached to "More", "Keep its wallpapers" (they come back if you add it again) or "Forget its N wallpapers". |
| "Add" | Opens, attached to the button: "Provider…" (the photos of a provider, at random), "From my library…" (filters as chips, without writing anything), "Folder…" (and what arrives in it later) and "Chosen by hand". |
| The wallpapers chosen by hand | On the page itself when they are the only source; with other sources, a click or Enter on the "Chosen by hand" row opens them; Esc comes back. Each with Remove (it removes only that wallpaper; it shows on the wallpaper under the pointer or chosen with the keyboard, and Delete does the same) and the handle for ordering, with "Add wallpapers…" and "Add the pictures of a folder, once…" (it copies what is in the folder now; "Folder…" in "Add" is the one that follows it). Above them, at the right end, "Remove all" in coral words. |

A source shows all its wallpapers before repeating one, and the weight decides how many of the
changes are its own: weights 3 and 1 give three of every four changes to the first. A new list
with no wallpapers says "This list is empty", with "Add wallpapers…" as its main button and "Add a
source"; "What it shows" appears once it has wallpapers or another source. A source with
nothing to show says so and gives its turns to the others until it has wallpapers. "New list…"
makes the list at once with a free name ("New list", "New list 2"…) and opens its page with the
name ready to write over; the sources are chosen there. With one source the page says nothing about
how sources work; with several it says how many it has. The same is done from the
terminal with `reiwand-ctl playlist source`.

The first row, "Rotation", is always there: while the list rotates it says when it changes next
and offers "Stop the list" (its notice offers "Undo"); when stopped it offers "Start". Under
"Changes every", "Order" and "Or at fixed times", which holds the times of day: the list changes at
whichever comes first, and each change starts the interval again. "Rules and history" holds the
search, the other rules and the history; "Remove the list" is the last row of the page. The search
shows "e.g. snow" while it is empty.

Ctrl+↑ and Ctrl+↓ move the chosen wallpaper.

On a source, ↑ and ↓ go to the next or previous source, ← and → change its weight, Enter opens
"Actions" ("Chosen by hand" opens its wallpapers), Delete removes it and Ctrl+↑ and Ctrl+↓ move it. "Add" is reached with Tab.

To remove several wallpapers chosen by hand at once:

| To | Do |
|----|----|
| Choose one | Ctrl+click or Space |
| Choose a range | Shift+click, or Shift with ↑ and ↓ |
| Choose all | Ctrl+A or "Choose all" |
| Remove the chosen | "Remove" on the line above, or Delete |
| Leave | "Stop choosing" or Esc |

Removing one wallpaper, several, all of them, or "Chosen by hand" with its wallpapers is not asked first: the
notice offers "Undo" for 30 seconds, which puts them back in their places, and another notice does
not push it away. With the keyboard, press Ctrl+Z while the notice shows (the keys at the bottom say
"Ctrl+Z Undo"); the focus stays where you were. The arrows go through the rows and the wallpapers and never stop on "Remove
all"; reach it with Tab or the pointer. It works with Enter or a click, not with Space, so Space
only chooses.

### More

- Search (a list with a search fills itself) and "Make manual", for a list of one source; with
  several, the sources are changed in "What it shows". A folder that keeps adding what arrives in it
  is a source: "Add › Folder…".
- The rules. "Days" are chips: turn on the days it may change (none means every day). "Change
  at" lists each time as a chip (a click removes it); type a time as HH:MM and press Enter to add
  one. "Transition length" goes from "Default" to 10 s in steps of half a second.
- The History.
- "Remove the list", with "Remove" in coral words; it is not asked first, the notice offers "Undo".

## Changing the wallpaper with a preview

Open it from the tray, a shortcut or `reiwand-ctl next --preview`. A small window opens centered on
your screen, with the rest dimmed.

The chosen wallpaper is shown large in the center and its neighbors, sharp, at the sides. Below are
its name and its position.

| To | Do |
|----|----|
| Move the selection | ← and →, the wheel, or a click on a neighbor |
| Apply and close | Enter, or a click on the central one |
| Close without changing anything | Esc, or a click outside |

More in [changing the wallpaper with the keyboard](../keyboard-switching.md).

## The tray

On Plasma, the tray icon opens a panel with:

- what is playing now ("“…”, 2 of 5"), with room for two lines of title so nothing below it moves
  when the wallpaper changes;
- Previous, Pause or Resume, Next;
- "Master volume" and "Mute all", always in the same place; with one screen and a wallpaper without
  sound they stay there turned off, and say "This wallpaper has no sound".

Notes about the wallpaper (flashes, left-out effects, what it may use) come below these controls.
To change the wallpaper use the keyboard shortcut or the app.

"More" brings favorite, adjust, filter and remove. The Reiwand icon in the header of the panel and the right-click menu of the tray icon ("Open Reiwand" and "Settings…") open the app.

Under each screen, "Statistics" is closed until you click it; it then lists short pairs: the
quality level and why, the class of the graphics card (measured or from its model), the GPU time
per frame against its target, and what the level did last. A warning about a heavy scene stays
in view.

If the service is not running, the panel says so. If no screen shows Reiwand, the panel says so
and offers "Use Reiwand on this desktop", which sets the reiwand wallpaper type on every desktop of
Plasma.

After Reiwand is updated, Plasma keeps running the tray it loaded when it started. When the
service runs a newer version than the tray, the icon asks for attention and the panel says
"Restart to finish the update", with "Restart" (which starts Plasma again with the new tray),
"Later" (which hides the notice until Plasma starts again) and "Details" (the versions and what the
restart does). Logging out and in also loads the new
tray, except with the Flatpak: Plasma runs its own copy of the wallpaper plugin and tray, which
only `reiwand-plasma | sh` refreshes, so there "Restart" copies the installed ones into
Plasma first and then starts Plasma again.

With the Flatpak, a `flatpak update` leaves the service running the old version too, so the tray
also looks at the version installed (it runs `flatpak list` on the computer when it starts, when it
opens and every 15 minutes). When a newer one is installed and the service runs from the
Flatpak, the icon asks for attention and the panel shows the same notice; there "Restart" copies the new
wallpaper plugin and tray into Plasma (`reiwand-plasma | sh`), stops the old service (only the
service: an open app window and its edits stay) and restarts Plasma, which starts the new service.
"Later" hides it as above. Without the Flatpak nothing of this runs.
