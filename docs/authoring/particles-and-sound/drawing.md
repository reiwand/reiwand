# How particles are drawn

On this page: `render`, instances and how many fit.

## How they are drawn (`render`)

| Field | What it does |
|-------|--------------|
| `texture` | An image asset, which is split into frames with the `atlas` or the `rects` of the asset. Without it, soft discs. |
| `frames` | `time` (at `fps`, 12 by default), `life` or `random`. |
| `blend` | How the system is laid on the picture, always written: `layer` (the blend of the layer that draws it), or `normal`, `add`, `multiply`, `screen` or `exclusion` for this system alone. The children of a flock are drawn after their parent, each with its own `blend`: a `normal` smoke can give birth to sparks drawn `add`. The blends that read the picture below (`overlay`, `difference`…) are refused here, and so is a system that refracts and does not write `layer`. |
| `mix` | Blends a frame with the next. With `frames: life` the last frame of the life stays as it is until the particle dies; between two passes of `cycles` it blends into the first. |
| `cycles` | How many times the frames repeat over the life (1 to 64, with `frames: life`). |
| `size_over_life` | List of `[t, value]` (up to 64): multiplies the size. | In the particles panel, "Along the life of a particle" gives a curve to drag the points and, for color, a gradient bar.
| `color_over_life` | The same, with colors. |
| `brightness` | 0 to 16, can follow a value. It is the one of this system only: a child has its own, whatever its parent has. The brightness of the layer and of its `instance` multiply all of them. |
| `stretch` | `{ "mode", "time", "min", "max" }`, all four required: each particle is drawn as a stroke along its motion, centred on it (half ahead, half behind). `time` is the seconds of motion the stroke covers. `add` adds pixels to the side (`min` and `max` in pixels); `relative` multiplies the side (`min` and `max` in times the side, so it can end up shorter than the side). With `perspective` the stroke follows the path in depth: a particle that flies towards the viewer draws a streak away from the centre, and far particles draw shorter ones. |
| `trail` | A trail: `length` (1 to 16 steps, or up to 64 with `segments`), `width` (0 to 1), `segments`, `subdivide` (0 to 7), `uv_scale`, `uv_scroll`, `textured`, and `look`: `kept` draws each point of the trail with the color and size the particle had there, `present` gives the whole trail the color and size the particle has now. |
| `rope` | Joins the particles in a strip, in birth order: `width` (a number is pixels, the same for all the particles: `init.size` and the `taper` of a `between` shape do not change it; `{ "by_size": 1 }` makes the strip as wide as each particle, `0.5` half as wide, so it is thick where they are big and ends in a point where they shrink to nothing), `subdivide`, `smooth`, `uv_scale`, `uv_scroll`, and `uv_by`: `order` lays the texture by the place of each particle in the rope, `life` by its age, so a drawn shape stays in place while the particles flow. Root systems and `static` children draw it; `spawn`, `death` and `follow` children do not. |
| `order` | Which one is drawn on top: `newest`, `oldest`, `largest`, `smallest` or `lowest`. |
| `cutout` | `[start, end, opacity]`: turns the alpha of a soft texture into a hard edge. Only on the sprites: a trail, a long trail or a rope is drawn without it, so an `opacity` of 0 hides the sprites and keeps the ribbon. |
| `orient` | `screen`, `velocity` or `fixed` (with `angle`). |
| `lit`, `normal` | `lit`: lights them with the lights of the scene; `normal` is a `linear` normal map. |
| `refract` | `{ "normal", "units": "size", "amount", "color" }` (0 to 1, proportional to half the size) or `{ "normal", "units": "pixels", "shift", "color" }` (0 to 4096 canvas pixels, the same for any size and along the whole trail): they refract what is behind. `color` is required: `none` draws only the shift, `multiply` tints the shifted background with the color of each particle (with its texture, its `color_over_life` and its opacity; a white particle changes nothing) and `add` adds its color on top (a black one adds nothing). With these three the opacity of a particle is how much of the sprite it covers: a half-transparent drop shows half of the background unbent through it, and an opaque one shows only the bend. The alpha of its texture is not part of that: it only scales the bend, so a soft edge bends less than `shift` or `amount` and never fades into the unbent background. `light` adds the shifted background multiplied by the color (nothing darkens, and `brightness` multiplies that color with no upper limit: a white particle with `brightness` 2 adds twice the shifted background); with `multiply` and `add` the color, `brightness` included, stops at 1 on each channel. Trails and ropes paint their color the same. At Q2 the shift goes at half resolution and the color at full resolution; at Q1 and Q0 particles that refract are not drawn. |
| `shader` | An own effect with `stage: "particle"` (see [effects.md](../effects.md)). |

Quality levels `q2`, `q1` and `q0` let only 75 %, 50 % and 25 % of the particles be born, and
shorten or remove trails.

## Instances

`instance` on a particle layer changes the system only for that layer: `alpha`, `size`,
`brightness` and `color` multiply the look; `count` (0 to 4) the fraction of births; `speed` and
`life` multiply the initial velocity and life; `time_scale` the speed of time; `points` moves the
control points. All can follow values. A layer with `count`, `speed`, `life`, `time_scale` or
`points` moves its own particles; the others share those of the system. With a `count` value above
1, the layer reserves that many times `capacity`: if you link it to a property, give it a `clamp`.

## How many fit

The budget depends on the computer: 2,000 particles with software drawing, 5,000 on computers
without compute shaders and 10,000, 50,000 or 200,000 on the graphics card depending on its class.
Trails are limited to 0, 4, 8 or 16 steps. At the lowest quality level fewer fit. `reiwand-ctl
scene bench` says where they run, how many are alive and how long the simulation takes; if they run
on the processor (a card without compute shaders), the status says so and fewer are seen.

The [`rockets` layer of the example](../examples/advanced-particles/scene.json) makes a rocket with a
trail fly and burst into stars, and there are fireflies in the air.

# Sound

There are two ways to use sound: put it (a `sound` layer) and hear it (values that follow the sound
that plays on the computer).
