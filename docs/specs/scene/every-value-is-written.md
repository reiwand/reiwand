# Every value is written

A scene carries every value: the loader refuses a file that lacks a field and names its path (`"/layers/2/blur"
is missing. Reiwand does not fill in values: write it.`). Nothing is
completed silently and the engine keeps no hidden value for a field of the format.

- The value that the tables below call «prefilled» is the one the editor, `reiwand-ctl scene new` and
  `scene act` write when a field is created; it is a suggestion that is saved in the file, not a rule of the
  loader. A field with a range, a unit or a word lists them in the table; a field that follows another thing
  (the anchor of a layer, the canvas) carries an explicit word (`"anchor"`, `"canvas"`, `"auto"`), not a missing
  value.
- A block of an optional feature that the scene does not use (a mask, a trail, `camera3d`, `audio`, the effects of
  a layer…) may be absent from the file, or written as `null`: both mean the same, and the editor does not write
  it. A block that is present carries all its fields. A field whose `null` has a meaning of its own (the end of a
  playback, the frame cap) is always written.
- Where a table says «`null`» for an unused field, read it as the value of an unused block; where it says
  «without it», read «when the block is absent or `null`».
- The file classes of every field (block or value) are `crates/reiwand-scene/src/classes.tsv`, and the prefilled
  value of each, `crates/reiwand-scene/src/prefill.json`. The whole examples are the ones in
  `docs/authoring/examples`; the snippets of this page show the fields that matter for each point and are fragments.
- `schema` is `reiwand.scene/2`. Any other schema is refused (`unsupported schema "…", expected "reiwand.scene/2"`) by
  every reader and by the editor's checks; the editor does not save such a scene.
- A scene in `reiwand.scene/1` is converted by a step kept apart from the readers
  (`reiwand_scene::upgrade`), which knows only the previous format. It is a table (`LINES`), one line
  per field the new format adds or renames: each line receives the whole scene as JSON and writes
  the field with the word that keeps what the scene did before, then the step sets `schema`. A change
  of format adds its line there and its case to
  `a_scene_of_the_previous_format_is_converted_and_any_other_is_left`. Format 2 has two lines:
  every trail gets `"look": "kept"` and every rope gets `"uv_by": "order"`. The editor carries the
  unsaved changes of a converted folder over, without their undo steps: a step of the earlier
  format could bring back a block that lacks the new words.
  `reiwand_format::upgrade` applies it to what is stored: `package` rewrites the scene inside a
  `.wpak` (every other entry is copied as it is), checks that the result opens and only then
  replaces the file, keeping the earlier one beside it as `NAME.wpak.format-1`; `folder` does the
  same for a working folder and keeps `FOLDER.ENTRY.format-1` beside the folder, so nothing is added
  to what is packed. The daemon runs it at start over its packages and the library folders, the
  phone over its own, and the editor when it opens a folder. A file that is not in the previous
  format is not touched, so a second start converts nothing; a scene whose converted copy does not
  open is left as it was and reported. A repository holds only what authors signed: `add` reads a
  package of the previous format through a converted temporary copy (`fresh`), and lists, verifies
  and stores the file as it was given; `install` checks the download as it arrived, then places the
  converted copy and the original beside it. `original(path)` gives the file that signature and
  repository checks compare: the kept one when it exists.

Fragment of a scene (a whole one has every field of its blocks; see `docs/authoring/examples`):

```json
{
  "schema": "reiwand.scene/2",
  "canvas": { "size": [1920, 1080], "fit": "fill", "background": "#0b1020", "blend_space": "linear" },
  "clock": { "max_fps": 60, "poster_time": 3.0, "seed": 42 },
  "assets": { "sky": { "path": "assets/sky.png" }, "mono": { "path": "assets/mono.ttf" } },
  "layers": [
    { "id": "sky", "type": "image", "image": { "prop": "style", "map": { "night": "sky" } },
      "effects": [{ "effect": "waves", "mask": { "texture": "lake" }, "params": { "amplitude": 4 } }] },
    { "id": "clock", "type": "text", "font": "mono", "size": 96, "text": { "clock": "HH:mm" },
      "anchor": "bottom_right", "transform": { "position": [-64, -64] },
      "opacity": { "timeline": "intro", "keys": [[0, 0, "out_cubic"], [1.5, 1]] } }
  ],
  "timelines": [{ "id": "intro", "duration": 1.5, "loop": "once" }]
}
```
