# Text

A `text` layer also takes these fields:

| Field | Meaning | Feature |
|-------|---------|---------|
| `fallback` | at most 8 more fonts (asset ids or system families) tried in order for characters `font` lacks; only `sans-serif`, `serif` and `monospace` are sure to exist, and content never sees the list of installed fonts | `fonts2` |
| `valign` | `top`, `center` (prefilled) or `bottom`: which edge of the text stays at the layer position while lines come and go (the vertical part of the default `origin`) | `text_layout` |
| `wrap` | `{ "width" (1 to 16384 px), "lines" (1 to 1000), "ellipsis" }` breaks lines at that width (after spaces and hyphens, between the letters of Chinese, Japanese and Korean, and inside a word longer than the line), keeps at most `lines` of them and ends a cut text with an ellipsis; `align` then works within that width | `text_layout` |
| `line_height` | 0.5 to 4 times the size: the distance between two baselines is `line_height` × `size` (it replaces the whole step); without it the step is the font's ascender − descender + line gap, at `size` (no rounding) | `text_layout` |
| `background` | `{ "color", "padding": [x, y], "radius" }`, a box behind the text | `text_layout` |
| `padding` | 0 to 1024 px of margin around the text for its effects | `text_layout` |
| `letter_spacing` | −100 to 1000 px between letters | `text_styles` |
| `advances` | `exact` (absent, today) or `whole`: how far the pen moves after each letter; `whole` cuts each advance down to whole pixels of the layer (`floor(advance · size / (ascender − descender))`) and each kerning toward zero, before `letter_spacing` is added, so the pen after n letters is a whole number of layer pixels | `text_advances` |
| `hinting` | `none` or `auto`, always written: `none` draws the outlines as the font has them (every text before `reiwand.scene/5`); `auto` draws the text at its `size` in pixels of the layer, hints each outline with the instructions of its font, or with the automatic hinter when the font has none (the outlines move up and down to whole pixels, not along the line), cuts each advance down to a whole pixel as `advances: whole` does, gives each pixel the coverage of its letter in 256 levels rounded down, and centres the text across on the box made of the start of the line and the whole-pixel boxes of its hinted letters, not rounded. Its first baseline is placed from the layer position by `valign`, whatever the `origin`, padding or effects: with `top`, the ascender A (rounded up to a whole pixel) below it; with `center`, (A − (lines − 1) × line advance) / 2 below it, not rounded; with `bottom`, so that the last baseline is the descender D (its size rounded up to a whole pixel) above it. Its picture is that box (up and down from the ascender to one line height below it, or further where a letter reaches) with `padding` around it. With effects, the effects run on the pixels of that picture, the last pass too, and the result is scaled to the screen in the last draw, so `effect_density: picture` runs the effects on the pixels of the layer. Refused (`/hinting`) with `render: sdf` and with `render: auto` on a text that has `outline`, `shadow` or `blur`, which draw the letters from a field at a reference size | `text_hinting` with `auto` |
| `letters` | `one_picture` or `own_boxes`, always written: `one_picture` draws the text as one picture (every text before `reiwand.scene/5`); `own_boxes` draws each letter in its own box, the whole pixels its letter covers in that picture: a pixel of the screen is drawn only when its centre falls inside one of these boxes (the left and top edges inside, the right and bottom ones outside), so the softening of a text shown smaller or larger than its pixels stops at the edge of each letter. Refused (`/letters`) where `hinting: auto` is refused. Under `lighting` the text is drawn as one picture | `text_letter_boxes` with `own_boxes` |
| `effect_input` | `premultiplied` or `blended`, written on a text with effects and refused as missing there: what the layer hands its first effect. `premultiplied` (every text before `reiwand.scene/5`) gives the colour already multiplied by the coverage `a` of each pixel and alpha `a`. `blended` clears the picture of the layer to what is behind it with alpha 0 and draws the letters over it with the coverage as the weight of both colour and alpha, so the effects see colour `B + a × (C − B)`, `C` the colour of the text and `B` what is behind, and alpha `a²`; the picture is not kept between frames. With `effect_output` `straight` the last draw then mixes by the alpha the last effect writes | |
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
