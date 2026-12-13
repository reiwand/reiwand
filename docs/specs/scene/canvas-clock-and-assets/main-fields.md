# The main fields

- `canvas.size` is the reference size in pixels (`1..=16384`); coordinates have their origin at
  the top left and angles are clockwise degrees. `fit` (`fill`, `fit`, `stretch`,
  `center`) is the placement the scene is applied with; the placement chosen for each screen then
  places the canvas there (`package/display-and-playback.md`). The editor, `scene render` and the
  thumbnails use `fit`. `background` is `#rrggbb[aa]`.
  `blend_space` is `linear` (prefilled) or `srgb`, which mixes encoded values as most editors do.
  Every layer composites onto what is below it in that space, for every blend mode and every drawn
  type (particles included), and effects read it too.
- `clock.max_fps` caps the frame rate (`1..=240`, or `"display"`, also `0`, to follow the refresh
  rate of each output for motion that gains from it; prefilled 60), `poster_time` is the instant
  shown where motion is not wanted or where the device cannot run the scene even at its lowest
  quality level, and the one drawn as the library thumbnail of a package without a preview picture (with clocks and
dates at the local time it is drawn), `seed` feeds procedural effects; `"seed": null` picks a new seed each time the
  scene starts, so its random patterns differ every time (`fresh_seed`, which every platform runs).
  Reaching an instant far into the scene (a poster or a held preview, up to a day) runs the
  timelines, videos and bones step by step but poses the bones every step only in the last 10
  seconds (before that, once every 10 minutes), so the
  springs of the bones settle as they would after a long pause; a looping timeline keeps its place
  exact however long it plays.
- `assets` maps at most 256 ids (`[a-z0-9_]{1,32}`) to `{ "path", "linear", "atlas" }`. Images
  (PNG, JPEG, WebP, GIF, BMP), fonts (TTF, OTF), videos (WebM, MP4, MKV, stored uncompressed),
  sounds (Ogg Vorbis, Opus, FLAC or WAV, see "Sound") and color lookup tables (`.cube`,
  `LUT_3D_SIZE` 2 to 65, domain 0 to 1, at most 16 MiB each and 64 MiB of table data per scene; a
  file named by several ids is read once) are used.
  `linear` marks data images such as depth or flow maps, which are read without color decoding.
  `scene.json` is at most 8 MiB. The pictures a scene shows at one time take at most 512 MiB once
  decoded (256 MiB on the phone), 4 bytes a pixel, own levels included; what it carries is not
  limited by that. A scene whose pictures all fit loads them all when it starts. A scene that
  carries more loads each picture when a layer that uses it is first drawn (its image, the
  texture of its mesh, its masks, the textures of its effects and its light maps; a layer is
  drawn when it is visible with some opacity or masks another) and reads only the size of the
  others. Pictures used by particles, 3D models and lights, and
  pictures of the user that are not assets of the scene, are always loaded: together with any
  decoded copy that cannot be read again they must fit, or the scene is refused when it loads.
  Every picture, loaded or waiting, keeps the size limits of a picture. A picture stays loaded while there is room; when a newly shown one needs room, the
  ones no drawn layer uses leave, the one drawn longest ago first. A layer whose pictures do not
  fit beside the ones already drawn is left out, with its subtree, and named in the notice of
  what was left out (the state of the wallpaper, the editor), and is drawn as soon as they fit; the
  rest of the scene keeps drawing. A running wallpaper decodes a newly shown picture off the
  frame: the layer appears when its picture is ready, and the first frame of a scene waits for
  all of its pictures; stills (`scene render`, posters, captures) always wait.
