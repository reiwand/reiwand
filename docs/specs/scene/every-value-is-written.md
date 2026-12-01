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
- `schema` is `reiwand.scene/9`. A scene of an older schema (`reiwand.scene/4`) is refused with «This version of
  Reiwand cannot read this scene: it was made for an older version (reiwand.scene/4). To use it again, write in its
  file the fields that reiwand.scene/9 adds and build the package again», by every reader and by the editor's
  checks; the editor does not save it, so that no file mixes fields of two formats; any other
  schema is refused (`unsupported schema`). No reader reads an older one. The only conversion is the upgrade step of the major version that made the format (`reiwand.scene/8` to `/9` in the library and in editor projects, see `docs/user/installation/updates-and-versions.md`); otherwise the author writes the new
  fields (`3` adds `render.blend`, see `particles.md`, and `births` on every emitter, `"engine"` for the births the engine draws; `4` adds `prewarm_each` on every child of a particle system, `0.0` for none; `5` adds `canvas.parallax.follow` and `canvas.parallax.rate`, `"spring"` and `6.67` for how the layers followed the pointer before, `over` on every effect use, `"box"` for the layer box as before, `effect_density`, `effect_edge`, `effect_output` and `effect_plane` on every layer with effects, `"screen"`, `"exact"`, `"premultiplied"` and `"screen"` for how it drew before, `effect_input` on every text layer with effects, `"premultiplied"` for what its effects were given before, `sample_y` on every `noise_field` force, `"down"` for how it read before, `first_step` on every particle system, `"at_start"` for how it stepped before, `depth` and `depth_speed` on every table of births, one 0 per birth for the flat births of before, `posing` on every mesh layer, `"intermediate"` for how it was posed before, `alpha_mix` on every mesh layer, `"light"` for how its soft edges mixed before, `filter_values` on every mesh and image layer, `"light"` for how their pictures were filtered before, `hinting` on every text layer, `"none"` for the outlines as the font has them, and `letters` on every text layer, `"one_picture"` for the text drawn as one picture as before; `6` adds `drag_law` on every particle system, `"exponential"` for how drag slowed it before, `drag` on every `perspective`, `"plane"` for the speeds it slowed before, and `sample_depth` on every `noise_field` force, `"away"` for how it read before; `7` adds `angle_exponent` on the `tilt` of every particle system, `1.0` for the even spread of before, and writes every `gravity` force as `{ "plane", "depth" }`, the old pair as `plane` and `0` for the depth it never pulled before; `8` adds `clock` on every `noise_field` force, `"with_prewarm"` for the field that drifted also during the prewarm before; `9` adds `number` and `y` on every `oscillate` force, `"force"` for the number each force drew for itself before and `"quarter_turn"` for the y axis that ran a quarter turn ahead of x before, and `levels` on every asset, `"built"` for the smaller copies made from the picture as before, and `effect_area` on every layer with effects, `"canvas"` for the effects that read only the part of the layer inside the canvas before) and builds and signs the package again.

Fragment of a scene (a whole one has every field of its blocks; see `docs/authoring/examples`):

```json
{
  "schema": "reiwand.scene/9",
  "canvas": { "size": [1920, 1080], "fit": "fill", "background": "#0b1020", "blend_space": "linear" },
  "clock": { "max_fps": 60, "poster_time": 3.0, "seed": 42 },
  "assets": { "sky": { "path": "assets/sky.png" }, "mono": { "path": "assets/mono.ttf" } },
  "layers": [
    { "blend_space": "canvas", "id": "sky", "type": "image", "filter_values": "light", "image": { "prop": "style", "map": { "night": "sky" } },
      "effects": [{ "effect": "waves", "mask": { "texture": "lake" }, "params": { "amplitude": 4 } }] },
    { "blend_space": "canvas", "id": "clock", "type": "text", "font": "mono", "size": 96, "text": { "clock": "HH:mm" },
      "anchor": "bottom_right", "transform": { "position": [-64, -64] },
      "opacity": { "timeline": "intro", "keys": [[0, 0, "out_cubic"], [1.5, 1]] } }
  ],
  "timelines": [{ "id": "intro", "duration": 1.5, "loop": "once" }]
}
```
