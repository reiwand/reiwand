# Putting effects on a layer

On this page: the effect list of a layer and its masks.

## Putting effects on a layer

Each layer has an `effects` list of up to 16 effects. They are applied in order: the first acts on
the layer as it is, the second on the result of the first, and so on.

```json
    {
      "id": "background", "type": "image", "image": "sky",
      "size": [1920, 1080], 
      "effect_plane": "screen",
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

An image or a video that the screen shows smaller than its size
runs every pass of its effects on its own texels, except the last pass of the last effect, which
runs once per pixel of the screen, lined up with its pixels at any ratio. Waves, shake or a mask
then move the fine picture, not a smaller copy of it. It costs more, as many texels as the picture
shows; the quality levels still lower it (0.75 at Q2, 0.6 at Q1, 0.5 at Q0). A picture the screen
shrinks more than 2.5 times, such as a large picture in the small live preview of the library,
runs its effects on the pixels of the screen, from its smaller levels, so it shows no moiré. A
text with `hinting: auto` has no such limit: every pass, the last one too, runs on the pixels of the
text however small the screen shows it, and the result is then read once per pixel of the screen. A
clock written large, shrunk and given a soft effect keeps even letters. An
image or a video the screen enlarges follows the same rule at full quality: every pass on its own
texels and the last pass of the last effect once per pixel of the screen, so fine detail drawn by
that pass stays sharp. That pass reads the picture with its own filter (`nearest` keeps its
blocks) and the layer ends where it ends without effects. A mesh and the layers with no picture of their own (solid, text, group, adjustment) run them
on the pixels of the screen; on a mesh, the effects with `"over": "sheet"` run every pass on its
picture and the posed mesh reads the result once.

On a canvas with `hdr` false and `blend_space` `srgb`, the result of a layer with effects drawn in
the normal blend mode, with no mask, is kept at 16 bits per channel and mixed over what lies below in
one step, so each pixel is rounded once: `round(colour + below × (1 − alpha))`, halves up. The
rounding is done before the graphics card stores the pixel, so every card gives the same level. A
graphics card that cannot draw into 16-bit textures keeps the 8-bit result, one level away at most.

A layer without effects, and any layer on a `linear` canvas, is mixed by the graphics card on the
8-bit canvas with the rounding of that card. One such layer is a level away at most, but many very
faint layers one over another (a fog made of 60 layers at `opacity` 0.02) drift in tint by tens of
levels, differently from card to card, and the tint changes again when an effect is added to them.
`hdr` true keeps their colour: the canvas then holds 16 bits per channel and takes more memory.

A layer with effects writes `effect_plane`, which says in which plane the effects of a turned layer run:

- `screen`: in the plane of the screen, after the turn.
- `layer`: in the layer's own plane. The turn is put back when the result is drawn, with one
  bilinear sample per pixel of the screen. A turned image runs
  its effects on its own texels, as an image that is not turned does. An effect that shifts or
  lights the picture towards one side of the screen turns with the layer.
- `layer_sharp`: as `layer`, and the last pass of the last effect is drawn through the turn, once
  per pixel of the screen. Nothing reads the result again, so a turned picture with fine detail
  and a wave or a shake is as sharp as the same layer upright. With a tilt or a camera with
  perspective, a last pass with a vertex stage or a grid of its own, or a last effect that mixes
  through a mask, it draws as `layer`.

A layer that is not turned draws the same with the three. The first effect writes `screen`.

The effects of a layer larger than the canvas see the whole layer, also what lies past the
canvas: a wave, shake or shift on a background drawn a little larger than the canvas (scale 1.02
to 1.1) shows the picture's own pixels at the edge. It costs more, because the passes run on the
whole layer: at most 16 million pixels and 8192 a side; a larger layer runs on the part inside the
canvas. Past the end of the picture the last row still repeats.

In the editor, every action that gives a layer its first effects writes `"effect_plane": "screen"`
when the layer does not have it yet: adding an effect, and also a `set` or
`add` of the whole layer, of its list of effects or of one effect in that list.

### Effects on everything below

An adjustment layer (`adjustment`) applies its effects to everything below it. It is the way to
give a finish to the whole scene, like the glow and the grain of the example:

```json
    {
      "id": "screen", "type": "adjustment", 
      
      "effect_plane": "screen",
      "effects": [
        {
          "effect": "bloom",
          "params": {
            "threshold": 0.7, "intensity": 0.8, "radius": 24, "knee": 0.5,
            "levels": 1, "saturation": 1.0, "scatter": 0.5, "tint": "#ffffff"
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
- A part of the sheet the effects leave as it was keeps the colour the picture stores, also in its invisible pixels, so an effect that returns its input draws the mesh as without it, outline included.
- A part the effects change takes the colour they return, taken as multiplied by alpha: where an effect leaves alpha 0 it keeps no colour and the posed mesh fades to black there.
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
beyond the screen keeps the color of its outermost pixels. On a layer larger than the canvas they read
the part of the layer past the screen instead, up to the end of the layer.

## Masks

A mask limits an effect to a part of the layer, and it can be an image, another layer or a shape:

```json
    {
      "id": "background", "type": "image", "image": "sky",
      "size": [1920, 1080], 
      "effect_plane": "screen",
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
