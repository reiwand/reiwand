# Keys and the library

How to move around the app with the keyboard, and the Library screen, where you see and set the
wallpapers you already have. The names are the ones you see in the app.

## Keys

The line at the bottom right shows only the keys that work where you are.

| Key | Shown as | What it does |
|-----|----------|--------------|
| **← → ↑ ↓** | "Move around" | Moves inside a block (the menu, a row, a list). |
| **Tab** | "Next part" | Moves to the next block (menu, "now", actions, page). |
| **Enter** | "Open" | Does the main thing of the block. In the menu, it opens the chosen word. |
| **Esc** | "Back" or "Go to the menu" | Goes up one level. If there is no level to go up, it moves focus to the menu. |

From a cover in the library,
Tab goes through its buttons and then to the controls of "now". With a panel or a question open,
the line shows the keys of the panel, and Enter presses the button that has the focus.

> **Note:** In the editors, Esc does not leave: the back word at the top does.

Focus is shown with a light ring. A volume slider lights as one pill with its speaker when the
pointer is over it, and the keyboard shows the normal focus ring on the speaker or on the slider,
whichever has it; the arrows move it, and so does the mouse wheel with
the pointer over it, with no click first. While you move it, it stays where you leave it: the
volume the service reports only moves it again once the service reaches the last value you chose,
or after three seconds with no answer, so a fast wheel never makes it jump back to an old value.

A button that changes function in place ignores the mouse for half a second, so that a double
click does not do what you did not ask for.

## Library

What it is for: seeing and setting the wallpapers you already have.

### The shelf and the card

The **Shelf** is a row of covers at the bottom. It opens on the wallpaper you have on the desktop.
Under the lit cover is its card with the name, the type, the size and the actions.

| Action | What it does |
|--------|--------------|
| **Set as wallpaper** (Enter) | Sets it right away. With several screens it reads "Set as wallpaper ⌄" and opens a menu with each screen and "All screens"; a screen that already shows it is off there. On the wallpaper you already have everywhere the button stays in place, off, and says "On your desktop". |
| **Options ›** | Opens the wallpaper's panel (see [Options of a wallpaper](#options-of-a-wallpaper)). |
| **Edit a copy…** | On a scene saved as a package. The copy is a new project and the original does not change. |
| **Right click**, or the menu key, on a cover | Opens a menu with the same actions. |

The window fits half of a full HD screen (954 × 684 at the smallest); in a low or narrow window the
header keeps the title, the playback buttons and the permission requests, and the search box gets
narrower so the bar stays on one line. When the window is too short for the lit card, the part of
the library under the bar scrolls: a
scroll bar appears and the focused button is brought into sight. The mouse wheel over the shelf or
the bar then scrolls the library first, and turns the shelf once it reaches the end. The line of
keys at the bottom hides while the card's buttons, or its open **Details**, would reach it.

**Marks on the cover**:

- "In use", or "On …" with the name of the screen.
- A note if the file is missing or damaged. Its card then offers **Show in folder** and, for a
  damaged file, **Details** with the reason.
- A note if it has flashes and they are turned off.

### Importing packages

**Add wallpapers…** also takes `.wpak` files, one or several, and puts them in your library. There
is no need to ask where they end up.

`.wpak` files are also imported:

- by dragging them onto the window;
- by double-clicking one, or with "Open with Reiwand" (also several at once, with the app open or
  not);
- with `reiwand-ctl pkg import`.

The app then says what was added, as Import does.

A picture or a video opened with Reiwand asks, as "Add wallpapers…" does, whether to copy it to the
library or leave it where it is.

The package is checked for damage or tampering:

- A tampered one is rejected with a notice.
- If it has no known signature it is imported anyway and its card says "Unverified signature".
- Importing a newer version updates the wallpaper you already have, with its rating, favorite,
  tags and playlists, also when this version of Reiwand no longer reads the one you have.
- The card of an imported wallpaper this version of Reiwand no longer reads says "This version of
  Reiwand cannot read this scene" ("… this wallpaper" for another kind). "Cannot read" covers:
  - a scene made for another scene format;
  - a package in a format this version does not know, or whose file is damaged so that it does
    not open.

  It never covers an image or a video, a web page or any other package this version opens, a
  package it reads but this computer cannot show, or a wallpaper of a library folder or installed
  from a repository. The filter `unread:yes` shows them.
- When two or more imported wallpapers are like that, the card also offers "Remove all N this
  version of Reiwand cannot read…". It asks "Remove the N imported wallpapers this version of
  Reiwand cannot read?" ("Their copies in the library are deleted; a newer version of one can be
  imported again."). On "Remove" it removes them from the library and **deletes their copies for
  good**: nothing is kept to bring back, and their rating, favorite, tags and playlists go too. A
  wallpaper whose file is missing or damaged does not offer it.
- Such a scene comes back only by importing a version made for this one. Import it **before** removing the old one: the new
  version then takes the place of the old entry and keeps its rating, favorite, tags and
  playlists. After a removal it comes back as a new wallpaper.
- With an older one the app warns and offers "Use the older one".

The **Local** filter of the shelf shows only these wallpapers. They are removed from their cover
with *Remove from the library*.

### Filters and search

Ctrl+F, or simply typing a letter while the shelf or the words of the bar have the focus, goes to
the search box. A click on **Library** while you are in it closes the panel of a wallpaper and goes
back to the shelf.

The words of the bar are All, Scenes, Images, Videos, Web, From sources and Favorites, each with
its count. They say where you search: the search box says "Search in Scenes" (or the chosen word)
and accepts `tag:`, `kind:`, `fav:`, `provider:`, `rating:`, `orient:`, `res:` and `sort:`.

The funnel at the right end of the search box (**Filters**; it shows the count when something
filters) opens chips under it: Type (Packages, Assets), Tags and Only (4 stars or more,
Landscape, Portrait, 4K or more). While something filters, a line under the bar says "Searching in
…" with each active chip and its ✕, "Clear the filters" and how many of how many are shown. The
same filters work from the terminal with `reiwand-ctl lib search`, for example
`reiwand-ctl lib search 'kind:scene tag:sky rating:>=4'`.

### Adding wallpapers

**Add wallpapers…** is the one add button in the header. It opens the desktop file picker and
nothing else; the files you choose there are added at once. Pictures and videos are always copied
into the library, so moving or deleting the originals changes nothing; a symbolic link brings a
copy of the file it points to. `.wpak` packages are imported as they are.

- Dropping files on the window, or opening them with Reiwand, adds them the same way.
- In the terminal, `reiwand-ctl lib import` leaves files where they are unless you pass `--copy`.

### See all

**See all**, at the end of the shelf, shows the collection in a grid, with a scroll bar at its right edge that you can drag
when there is more than fits. The wallpapers set now come first. "Show shelf", at the
end of the grid, goes back.

The button beside the search box sorts the grid. It shows the order in use, or only its icon when
the bar has no room for the words:

| Order | What comes first |
|-------|------------------|
| **Newest first** | The wallpapers set now and the rest of their list, then the last ones added. It is the order the grid starts with. |
| **Oldest first** | The first ones added. |
| **Name A to Z**, **Name Z to A** | By name, with no regard to capitals or accents; the ñ goes after the n. Photos from a source that have no name of their own ("Photo from …") go last in both, together by source. |
| **Best rated** | The ones with more stars; the ones without a rating go last. |
| **Last used** | The last ones set; the ones never set go last. |
| **Random** | A shuffle that stays the same while you search, filter or add wallpapers. Choose it again to shuffle again. |

- A new order takes the grid to its start and keeps the wallpapers you had chosen.
- The order is not a filter: "Clear the filters" leaves it as it is. It lasts until you close the app.
- The shelf keeps its own order.
- A `sort:` typed in the search box wins over the button, which then shows what you typed.

### Several wallpapers

| To | Do |
|----|----|
| Choose one | Ctrl+click, the circle on the cover, or Space |
| Choose a range | Shift with an arrow |
| Choose all | Ctrl+A |
| Leave | "Stop choosing" or Esc |

The selection line offers "Rotate the chosen…", "List", "Tags" and "More" (favorite, rating,
flashes, remove).

### Keys in the library

| Key | What it does |
|-----|--------------|
| ← → | Move |
| ↑ | Goes up to the filters |
| ↓ | Opens the grid |
| Enter | Sets the wallpaper |
| Tab | Moves to the buttons of the card |

> **Note:** If the wallpaper service does not respond, the page says so and offers "Restart the
> service".

## Options of a wallpaper

To open the options of the wallpaper on your desktop without looking for it on the shelf, use
**Options ›** in the controls of the wallpaper at the top right, on any page (Tab reaches them,
Enter opens them in the Library).

The path is "Library › name" (Esc goes back). At the top are "Favorite" and "Set as wallpaper".

The panel holds:

- the preview;
- "Author options" (what the scene lets you adjust);
- "My presets";
- "Yours" (tags and lists);
- "More".

The author options can be changed whether the wallpaper is on a screen or not. They are kept: a
wallpaper on a screen takes each change at once, and one on no screen starts with them when you set
it. A wallpaper on several screens lists its options once for each screen.

Under "More" are the permissions of that scene, the sound, the name, the rating and "Remove from
the library…", which asks first.
