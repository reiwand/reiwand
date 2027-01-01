# Text

A `text` layer also takes these fields:

| Field | Meaning | Feature |
|-------|---------|---------|
| `fallback` | at most 8 more fonts (asset ids or system families) tried in order for characters `font` lacks; only `sans-serif`, `serif` and `monospace` are sure to exist, and content never sees the list of installed fonts | `fonts` |
| `valign` | `top`, `center` (prefilled) or `bottom`: which edge of the text stays at the layer position while lines come and go (the vertical part of the default `origin`) | `text_layout` |
| `wrap` | `{ "width" (1 to 16384 px), "lines" (1 to 1000), "ellipsis" }` breaks lines at that width (after spaces and hyphens, between the letters of Chinese, Japanese and Korean, and inside a word longer than the line), keeps at most `lines` of them and ends a cut text with an ellipsis; `align` then works within that width | `text_layout` |
| `line_height` | 0.5 to 4 times the size: the distance between two baselines is `line_height` × `size` (it replaces the whole step); without it the step is the font's ascender − descender + line gap, at `size` (no rounding) | `text_layout` |
| `background` | `{ "color", "padding": [x, y], "radius" }`, a box behind the text; the box and the letters are one layer: they are put together first and blended once with what is below, with the `blend` and the `opacity` of the layer (with a `blend` other than `normal` or an `opacity` below 1 the layer is drawn apart, as with `cache`) | `text_layout` |
| `padding` | 0 to 1024 px of margin around the text for its effects | `text_layout` |
| `letter_spacing` | −100 to 1000 px between letters | `text_styles` |
| `grid` | `free` or `screen`, always written: how far the pen moves after each letter. `free` follows the font; `screen` lays the letters on the pixel grid: it cuts each advance down to whole pixels of the layer (`floor(advance · size / (ascender − descender))`) and each kerning toward zero, before `letter_spacing` is added, so the pen after n letters is a whole number of layer pixels. A `mesh` layer has the same field | `text_grid` with `screen` |
| `hinting` | `none` or `auto`, always written: `none` draws the outlines as the font has them; `auto` draws the text at its `size` in pixels of the layer, hints each outline with the instructions of its font, or with the automatic hinter when the font has none (the outlines move up and down to whole pixels, not along the line), cuts each advance down to a whole pixel as `grid: screen` does, gives each pixel the coverage of its letter in 256 levels rounded down, and centres the text across on the box made of the start of the line and the whole-pixel boxes of its hinted letters, not rounded. Its first baseline is placed from the layer position by `valign`, whatever the `origin`, padding or effects: with `top`, the ascender A (rounded up to a whole pixel) below it; with `center`, (A − (lines − 1) × line advance) / 2 below it, not rounded; with `bottom`, so that the last baseline is the descender D (its size rounded up to a whole pixel) above it. A, D and the line advance are taken as FreeType takes them at the size: the size turned into pixels per em and rounded to 1/64, the font units scaled in 16.16 fixed point, A rounded up, D rounded down (its size up) and the line advance (the font's line height) rounded to a whole pixel, halves up, unless `line_height` is set. Its picture is that box (up and down from the ascender to one line height below it, or further where a letter reaches) with `padding` around it. With effects, the effects run on the pixels of that picture, the last pass too, and the result is scaled to the screen in the last draw, so the effects run on the pixels of the layer, however much the screen shrinks it (the limit of 2.5 times is for images and videos, see [layers.md](layers.md)). Only a picture of more than 4,194,304 pixels (2048 × 2048), counting what its `margin` and the reach of its effects add, shrunk more than 2.5 times, runs them on that many, so a small preview of a very large text stays light. Refused (`/hinting`) with `render: sdf` and with `render: auto` on a text that has `outline`, `shadow` or `blur`, which draw the letters from a field at a reference size | `text_hinting` with `auto` |
| `outline` | `{ "color", "width" (0 to 64 px) }` | `text_styles` |
| `shadow` | `{ "color", "offset": [x, y], "blur" (0 to 64 px) }` | `text_styles` |
| `blur` | 0 to 64 px | `text_styles` |
| `render` | `auto` (prefilled), `raster` or `sdf`, which draws from a distance field so that the size can change without drawing the letters again | `text_styles` with `sdf` |

Outline, shadow, blur and letter spacing may be bound like other values.

Outlines, shadows and blurs are drawn from a distance field: the letters are drawn once, the GPU
spreads their edges into distances with a jump flood (a few passes over a texture of the text, made
once each time the text, its layout or the room of its styles changes), and the shader draws the
fill, the outline, the shadow and the blur from it, so a change of their colors, widths, offsets or
blurs changes only numbers. With `render: auto` a text with a style uses the field at a reference
size (twice its size, from 16 to 256 pixels), so it grows and shrinks without being drawn again;
`raster` draws it again at its size on the screen, as plain texts are, and `sdf` uses the field
even without a style. The texture keeps room around the letters for the widest style, rounded up to
a power of two, so animating a style within that room draws nothing again. At the lowest quality
level shadows blur at most 4 pixels. The GPU makes the field in plain 8-bit textures, which every
GPU can draw into, packing each offset and each distance into two channels (16 bits), so styled
texts look the same on GPUs without 16-bit float textures and the processor never builds it.

A text is laid out again only when its text, size on screen or layout changes; its color, the color of
its background and its position never lay it out again. Each character comes from the first font of
`font` and `fallback` that has it, then from the system `sans-serif`, then from the first installed face
(regular upright faces first) that has it, chosen once per character and kept for the life of the font
set; only a character no installed face has is drawn as the missing-glyph box. Inside a Flatpak the
host's `/run/host/fonts`, `/run/host/local-fonts` and `/run/host/user-fonts` are loaded when the
runtime's font configuration did not list them. Letters are placed one after
another with the kerning of their font, without joining or reordering them, so scripts that need
shaping (Arabic, Indic scripts) or right-to-left text do not show correctly yet. A font file is at most
32 MiB, also once a `.woff2` is unpacked; a font that cannot be read is replaced by the system one.
The service and the phone take the size of a font in a package from its entry in the archive and do
not read a larger one at all.
`size` is the height in layer pixels from the ascender to the descender of `font` (OS/2 typographic values when
the font asks for them, else the `hhea` ones), not the em: a font of 1000 units per em with an ascender of 900 and a
descender of −250 at `size` 115 has 100 pixels per em. Advances, kerning (the `kern` table, between letters of the
same font) and `letter_spacing` (layer pixels after each letter, not rounded) are in layer pixels at that scale; the
letters are drawn at the size of the screen, which changes nothing of where they are placed in the layer.
The text is drawn in the line box its font declares (its ascent and descent, times `line_height`)
plus `padding`: a letter that reaches beyond that box, such as a tall accent or the letters of a font
that declares its descent above the baseline, is cut at its edge unless `padding` leaves room for it.
