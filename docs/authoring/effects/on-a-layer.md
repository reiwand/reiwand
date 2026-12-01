# Putting effects on a layer

On this page: the effect list of a layer and its masks.

## Putting effects on a layer

Each layer has an `effects` list of up to 16 effects. They are applied in order: the first acts on
the layer as it is, the second on the result of the first, and so on.

```json
    {
      "blend_space": "canvas", "id": "background", "type": "image", "filter_values": "light", "image": "sky",
      "size": [1920, 1080], "effect_area": "canvas", "effect_density": "screen",
      "effect_edge": "exact", "effect_output": "premultiplied", "effect_plane": "screen",
      "effects": [
        {
          "effect": "color_adjust", "name": "color",
          "enabled": { "prop": "color_vivid", "invert": false },
          "params": { "saturation": 1.8, "contrast": 1.15, "exposure": 0.0, "hue": 0.0 },
          "optional": false,
          "over": "box"
        },
        {
          "effect": "waves",
          "params": {
            "amplitude": 10, "frequency": 5, "speed": 1.5, "angle2": 90.0, "count": 1.0,
            "direction": 0.0, "perspective": 0.0, "phase": ""
          },
          "mask": {
            "texture": "stain", "channel": "r", "feather": 0, "invert": false, "strength": 1
          },
          "enabled": true, "optional": false, "over": "box"
        },
        {
          "effect": "blur", "params": { "radius": 6, "amount": 1.0, "blend": "normal" },
          "mask": {
            "shape": { "rect": { "size": [1920, 260], "radius": 0.0 } }, "invert": true,
            "strength": 0.8, "channel": "a", "feather": 0.0
          },
          "optional": true, "over": "box", "enabled": true
        }
      ],
      "blend": "normal", "cache": false, "color": "#ffffff", "depth_test": false, "opacity": 1.0,
      "parallax": [0, 0], "solid": false,
      "transform": { "origin": "anchor", "rotation": 0.0, "scale": [1.0, 1.0], "skew": [0.0, 0.0] },
      "visible": true
    }
```

Each element of the list is a use of the effect:

> In these tables, *Prefill* is the value the editor and the templates write for you. The file still has to contain every field: the loader refuses a missing one and never fills it in (see `../specs/explicit-values.md`).

| Field | Prefill | What it does |
|-------|---------|--------------|
| `effect` | required | The id of the effect, one of those below or one of the package. |
| `params` | those of each effect | The parameters you change. Each one can be a fixed value or follow a property, time, sound or the pointer. |
| `enabled` | `true` | `false` turns it off without removing it. It can follow a property. |
| `mask` | no mask | Limits the effect to a part of the layer. See "Masks". |
| `optional` | `false` | `true` leaves out the effect, and not the scene, where it cannot run. |
| `name` | | A name of your own for this use, which scripts and links call it by. |

Parameters you do not set are worth what their descriptor says. In parameters of image type
(`texture`) you write the id of an image asset, and in those of table type (`lut`) that of a `.cube`
asset. An image can also be `{ "layer": "id" }`, a layer drawn separately (see
[scene.md](../scene.md)).

Points such as `center` or `source` are fractions of the layer (of the canvas, in an adjustment
layer). Those that have a `follow` switch move to the pointer while it is on the screen and return
smoothly to their place in a quarter of a second when it leaves.

To set them from the terminal:

```
reiwand-ctl scene act MY-FOLDER effects '{"add":{"layer":"background","effect":"waves","params":{"amplitude":6,"frequency":3}}}'
reiwand-ctl scene act MY-FOLDER effects '{"set":{"layer":"background","index":0,"params":{"amplitude":10}}}'
reiwand-ctl scene act MY-FOLDER effects '{"move":{"layer":"background","index":0,"to":1}}'
reiwand-ctl scene act MY-FOLDER effects '{"remove":{"layer":"background","index":0}}'
```

(`set`, `move` and `remove` take the place of the effect in the list, starting from 0.)
In the editor this is done from the layer's effects list, with *Add an effect*.

### Where the effects run

A layer with effects always writes `effect_density`, the place where they run:

- `screen`: on the pixels of the screen. A picture the screen shows smaller than its size is
  first brought down to the screen, and its effects read that smaller picture.
- `picture`: on the texels of the picture itself. An image, video or mesh shown smaller than its
  size runs every pass of its effects on its own texels, except the last pass of the last effect,
  which runs once per pixel of the screen, lined up with its pixels at any ratio, also one that
  differs between width and height, and also when that pass has a vertex stage of its own that
  places its points with `grid_position`. Use it when waves, shake or a mask move a fine picture
  that the screen shrinks: with `screen` the moved areas keep a fixed outline of the smaller
  picture. It costs more, as many texels as the picture shows; the quality levels still lower it
  (0.75 at Q2, 0.6 at Q1, 0.5 at Q0), keeping at least 4 texels on each side. A picture the
  screen shrinks more than 2.5 times, such as a large picture in the small live preview of the
  library or the shortcut, runs its effects as with `screen`, from its smaller levels, so it shows
  no moiré; nearer its size it stays on its texels. A picture the
  screen enlarges also runs on its own texels; with `screen` a turned or stretched image and a mesh
  run on one and a half times as many. On a mesh, the effects with `"over": "sheet"` run every
  pass on its picture, the last one included, and the posed mesh reads the result once; with
  `picture` the quality levels lower that sheet too. On a layer with no picture of its own
  (solid, text, group, adjustment), both words draw the same.

Scenes made before `reiwand.scene/5` write `screen`, which draws as they did. In the editor it is
the menu under the layer's effects list: *On screen pixels* or *On picture
texels*; with `reiwand-ctl scene act` it is
`layer '{"effect_density":{"layer":"background","density":"picture"}}'`. Adding the first effect
to a layer writes `screen`.

Two more values say how the result of the effects reaches the screen at the end, both always
written on a layer with effects:

- `effect_edge`: `exact` reads the result from edge to edge; `inset` reads it from 0.15 texel
  inside every side of the layer's box, stretched over the same box, as some other programs do.
- `effect_output`: `premultiplied` takes the colour the effects wrote as already multiplied by
  alpha; `straight` multiplies it by their alpha while drawing, each read on its own, so an effect
  that writes colour `c` and alpha `a` shows `c × a`.

`exact` and `premultiplied` are how scenes drew before; the first effect writes them.

A text with effects also writes `effect_input`, what its first effect is given. `premultiplied`, as
scenes drew before, gives the colour multiplied by the coverage of each pixel. `blended` gives the
colour of the text mixed over what is behind the layer by that coverage, with the coverage squared
as alpha; with `effect_output` `straight` and `effect_edge` `inset`, a copy effect then draws a text
as some other programs do. The first effect on a text writes `premultiplied`.

A third value, `effect_plane`, says in which plane the effects of a turned layer run:

- `screen`: in the plane of the screen, after the turn, as scenes drew before.
- `layer`: in the layer's own plane. The turn is put back when the result is drawn, with one
  bilinear sample per pixel of the screen. With `"effect_density": "picture"`, a turned image runs
  its effects on its own texels, as an image that is not turned does. An effect that shifts or
  lights the picture towards one side of the screen turns with the layer.

A layer that is not turned draws the same with both. The first effect writes `screen`.

A fourth value, `effect_area`, says what of the layer the effects see:

- `canvas`: only the part of the layer inside the canvas, as scenes drew before. An effect that
  shifts the read near the canvas edge finds the colour of the last row or column in the canvas,
  so the edge shows a flat band as soon as the effect moves.
- `layer`: the whole layer, also what lies past the canvas. A wave, shake or shift on a background
  drawn a little larger than the canvas (scale 1.02 to 1.1) then shows the picture's own pixels at
  the edge. It costs more, because the passes run on the whole layer: at most 16 million pixels
  and 8192 a side; a larger layer runs as `canvas`. Past the end of the picture the last row
  still repeats: at scale 1.02 the picture goes about 11 rows below a 1080-row canvas, so a shift
  of 16 rows still repeats the last 6.

A layer that lies inside the canvas draws the same with both. The first effect writes `canvas`.

In the editor, every action that gives a layer its first effects writes the five words with how
scenes drew before when the layer does not have them yet: adding an effect, and also a `set` or
`add` of the whole layer, of its list of effects or of one effect in that list.

### Effects on everything below

An adjustment layer (`adjustment`) applies its effects to everything below it. It is the way to
give a finish to the whole scene, like the glow and the grain of the example:

```json
    {
      "blend_space": "canvas", "id": "screen", "type": "adjustment", "effect_density": "screen",
      "effect_area": "canvas", "effect_edge": "exact", "effect_output": "premultiplied",
      "effect_plane": "screen",
      "effects": [
        {
          "effect": "bloom",
          "params": {
            "threshold": 0.7, "intensity": 0.8, "radius": 24, "capped": false, "knee": 0.5,
            "levels": 1, "limit": 1.0, "saturation": 1.0, "scatter": 0.5, "tint": "#ffffff",
            "unit": 0
          },
          "enabled": true, "optional": false, "over": "box"
        },
        {
          "effect": "vignette",
          "params": {
            "intensity": 0.45, "color": "#000010", "center": [0.5, 0.5], "radius": 1.0,
            "roundness": 1.0, "softness": 0.65
          },
          "enabled": true, "optional": false, "over": "box"
        },
        {
          "effect": "film_grain",
          "params": {
            "amount": 0.04, "fps": 12, "bias": 0.0, "blend": "overlay", "mono": false, "size": 1.5
          },
          "enabled": true, "optional": false, "over": "box"
        }
      ],
      "blend": "normal", "cache": false, "depth_test": false, "opacity": 1.0, "parallax": [0, 0],
      "redraw": false, "rgb": false, "size": "canvas", "solid": false,
      "transform": { "origin": "anchor", "rotation": 0.0, "scale": [1.0, 1.0], "skew": [0.0, 0.0] },
      "visible": true
    }
```

The canvas also has a glow of its own, `canvas.bloom`, which does the same as a `bloom` at the very
top (see [scene.md](../scene.md)).

### Effects on the sheet of a mesh

Every effect says in `over` where it runs. `"box"` is the usual place: the layer as it is drawn. On a mesh
layer, `"sheet"` runs the effect over the picture the mesh is cut from, before the bones turn and move its
pieces, and the mesh is then drawn from the result. Use it when an effect should act along the sheet and not
along the screen: a `waves` or `shake` effect with a picture mask drawn over the sheet, or an effect whose
neighbours must be the neighbours on the sheet. A piece that a bone turns by 90° then shifts along its own
`y`, as the sheet does, and not along the screen's `x`.

- `sheet` is accepted only on a mesh layer; on any other layer the scene is refused.
- The mask of a `sheet` effect is a picture (`texture`), read over the sheet. A layer or a shape mask is refused.
- The effects over the sheet run first, in the order of the list; the ones over the `box` run after, on the posed mesh.
- A mesh drawn from several pictures does not run its sheet effects, and the effect is reported as left out.
- A mesh with `"filter_values": "stored"` and `"posing": "pixels"` smooths the stored values of the result of its sheet effects; with `intermediate` it smooths them in light, and that is reported as left out.
- A part of the sheet the effects leave as it was keeps the colour the picture stores, also in its invisible pixels, so an effect that returns its input draws the mesh as without it, outline included.
- A part the effects change takes the colour they return. With `"effect_output": "premultiplied"` that colour is taken as multiplied by alpha, so where an effect leaves alpha 0 it keeps no colour and the posed mesh fades to black there. With `"straight"` the colour is taken as written: an effect that moves the picture can return the colour it read together with alpha 0, and the soft edge of the mesh keeps that colour instead of a dark fringe.
- In the editor, the effect has a «Runs over» choice, and `scene act` takes `over` in `effects` (`add` and `set`).

### Quality and cost

The quality level goes down with battery, heat or the power of the computer. Then effects change
like this:

- **Light** effects run at all levels.
- **Medium** ones are removed at `q0`, and at `q1` if you marked them `optional`.
- **Heavy** ones run their inner passes at a quarter size at `q1`.
- The pass that writes the result always goes at full size.

The catalog says which effects are light, medium or heavy. An effect that does not run at the
current level does not ask for its input, and neither does one whose `enabled` is turned off by a
property. What each one costs and what the whole scene costs is explained in [scene.md](../scene.md).

Blurs and distortions treat the edges of the screen as the edges of the image: a layer that goes
beyond the screen keeps the color of its outermost pixels. With `"effect_area": "layer"` they read
the part of the layer past the screen instead, up to the end of the layer.

## Masks

A mask limits an effect to a part of the layer, and it can be an image, another layer or a shape:

```json
    {
      "blend_space": "canvas", "id": "background", "type": "image", "filter_values": "light", "image": "sky",
      "size": [1920, 1080], "effect_area": "canvas", "effect_density": "screen",
      "effect_edge": "exact", "effect_output": "premultiplied", "effect_plane": "screen",
      "effects": [
        {
          "effect": "color_adjust", "name": "color",
          "enabled": { "prop": "color_vivid", "invert": false },
          "params": { "saturation": 1.8, "contrast": 1.15, "exposure": 0.0, "hue": 0.0 },
          "optional": false,
          "over": "box"
        },
        {
          "effect": "waves",
          "params": {
            "amplitude": 10, "frequency": 5, "speed": 1.5, "angle2": 90.0, "count": 1.0,
            "direction": 0.0, "perspective": 0.0, "phase": ""
          },
          "mask": {
            "texture": "stain", "channel": "r", "feather": 0, "invert": false, "strength": 1
          },
          "enabled": true, "optional": false, "over": "box"
        },
        {
          "effect": "blur", "params": { "radius": 6, "amount": 1.0, "blend": "normal" },
          "mask": {
            "shape": { "rect": { "size": [1920, 260], "radius": 0.0 } }, "invert": true,
            "strength": 0.8, "channel": "a", "feather": 0.0
          },
          "optional": true, "over": "box", "enabled": true
        }
      ],
      "blend": "normal", "cache": false, "color": "#ffffff", "depth_test": false, "opacity": 1.0,
      "parallax": [0, 0], "solid": false,
      "transform": { "origin": "anchor", "rotation": 0.0, "scale": [1.0, 1.0], "skew": [0.0, 0.0] },
      "visible": true
    }
```

(In the first effect with a mask, `waves` only acts where the `stain` image is light; in the
second, `blur` only acts outside a rectangle, and with the strength at 80 %.)

| Field | Prefill | What it does |
|-------|---------|--------------|
| `texture` | | An image asset. It must be `linear` if it is a data mask. |
| `layer` | | The id of another layer. It is drawn separately and masks by where it falls on screen. |
| `shape` | | A shape (see [layers.md](../layers.md)), centered on the layer and measured in its pixels. |
| `channel` | `luminance` with an image, `a` with a layer or shape | `r`, `g`, `b`, `a` or `luminance`. |
| `invert` | `false` | Masks the outside. |
| `feather` | 0 | Softens the edge. |
| `strength` | 1 | From 0 to 1: `mix(1, mask, strength)`. |

Set exactly one of `texture`, `layer` and `shape`. From the terminal:

```
reiwand-ctl scene act MY-FOLDER effects '{"mask":{"layer":"background","index":1,"shape":{"rect":{"size":[1920,260]}},"invert":true}}'
```

With `scene act FOLDER paint_mask` an image mask is painted with strokes and, in the editor, with a
brush (see [editor.md](../editor.md)).
