# Frame rate and automatic scene quality

This page explains how many frames per second each screen is drawn at, and how scenes pick their
quality level by themselves with `playback.quality` set to `auto`, the factory choice. To choose the level by hand, see
[Choosing the scene quality](choosing-scene-quality.md).

## Frame rate cap

`playback.max_fps` is `display` by default (*Match the display* in the app).

- **On power**, each screen is drawn at its refresh rate at most. That is the rate the compositor
  gives when presenting each surface or that of the `wl_output` mode, the RandR one on X11 or, on
  Plasma, the one KWin gives.
- **On battery**, it is drawn at that rate up to 60 frames per second. Battery lowers the quality
  (resolution and effects), not the pace.
- **A number** sets the cap:

```sh
reiwand-ctl config playback.max_fps 60
```

Except for videos, the GPU sets its own limit:

| GPU | Limit |
|-----|-------|
| Software rendering | 24 |
| Integrated GPU | 60, except light scenes |
| Dedicated GPU | follows the screen up to 240 (60 on battery) |

Videos stay at 30 with `display` and software rendering, and never exceed their own frames.

Nothing is drawn if nothing changes. `reiwand-ctl state` shows the rate (`refresh`) and the cap
(`fps`) of each screen.

## How a scene estimates its cost

Before drawing, a scene computes how much each frame costs. It counts its effects, the layers drawn
separately and the blends that copy the background, each by the part of the screen it occupies.
The estimate never picks the level. It sets the frame rate of light scenes, the cost warnings and,
with `auto`, keeps still a scene that weighs more than the computer's budget even at the lowest
level.

The effects of an image, a video or a mesh run at the density of their image. If the screen
enlarges it (a 2560×1440 canvas on a 1440×3040 phone shows each texel on 2.1 pixels), they work on
their own texels; at Q3 the last step of the last effect of an image or a video is drawn per pixel
of the screen, so its fine detail stays sharp, and the steps before it cost a quarter.

| Level | Effect density | Canvas drawn at, if the screen enlarges it |
|-------|----------------|--------------------------------------------|
| Q3 | full | full size |
| Q2 | 0.75 | one pixel per canvas unit (between three quarters and full size) |
| Q1 | 0.6 | 0.85 (between 0.6 and three quarters) |
| Q0 | 0.5 | |

The cost counts the densities that way. The reduced canvas sizes are pixels that would have no
more detail.

Old integrated GPUs (Intel HD and UHD, AMD APUs with Vega and similar) and computers with less than
4 GiB of memory have an intermediate level of their own.

## Measuring the graphics card

The first time a graphics card is used with a driver, a short render of about 300 ms measures how
long it takes and adjusts its class.

- The class is stored in `~/.local/state/reiwand/gpu-tier.json`, one per card.
- It is measured again only if the driver of that card changes.
- The measurement moves the class one step at most.
- If it lowers the class (a start with the computer busy can do so), it is repeated on the next
  starts, up to three times, and the best counts.

## Measuring each frame

While the scene moves, the time that each frame adds on the GPU, particles included, guides the
quality. That is what runs from when the GPU finishes the previous frame until it finishes this
one. So neither the wait behind a frame still on the GPU nor the passes that run at the same time
on tile GPUs count. The per-pass measurements only split that time among the effects.

Without GPU timestamps, it measures one frame in fifteen by waiting for the GPU.

## The automatic level

With `auto` every scene starts at the highest level, Q3, the first time it is shown on a graphics
card. While it is seen, the time of its frames is measured and judged, but the level never changes
in sight. A change waits for a moment nobody sees the scene:

- the next time it is loaded;
- on the computer, when its screen is covered by windows, paused (by you, on battery, or while the
  session is locked with `pause.when_locked`);
- on the phone, when the wallpaper is hidden: an app over it or the screen off.

From the twelfth frame, the average of the last 32 counts. Frames over double or under half of
their median are left out, so a stray spike does not count. The average is compared with the
interval of the frame rate the scene is drawn at.

| What is measured | Verdict | At the next unseen moment |
|------------------|---------|---------------------------|
| For 2 s over 85 % of the interval | `lower` | It goes down a level. |
| For 6 s under half of the interval, below the ceiling, on power and not hot | `room` | It tries the level above. |
| For 2 s over 85 % of the interval at Q0 | `lowest` | Nothing: it keeps playing at Q0. |
| Anything else | `fits` (or `measuring` before the twelfth frame) | Nothing changes. |

A level that was tried and goes down again becomes the ceiling of that scene: the automatic level
does not try above it again on that card.

### Memory per scene and card

The level, the ceiling and whether the last change was a try are kept in
`~/.local/state/reiwand/quality.json`, by graphics card (its adapter and driver) and by scene (its
package id, or its path). The next load starts there. When the driver of a card changes, the
levels of that card are forgotten and every scene starts again at Q3. The file keeps 8 cards and
1024 scenes at most; the oldest go first. The phone keeps the same file in its app files.

### Ceilings

Some states lower the most the automatic level may show. They too apply only when nobody sees the
scene, and they leave the remembered level alone:

| State | Most it shows |
|-------|---------------|
| On battery | Q2 |
| Power saving | Q1 |
| Warm | one level lower |
| Hot | Q0 |
| The package caps its level | that level |

`playback.lowest_below_percent` is a level you set: on battery under that charge every scene goes
to Q0 at once, as with a fixed `q0`.

The frame rate is the only thing that changes at once. It does not depend on the level: 60 frames
per second on battery unless you choose another.

Each change is written in the log of the service when it is made, with the levels, the ceiling,
the verdict and these thresholds.

## Fixed level

`q0` to `q3` fix the level, for all screens or for one (see
[Choosing the scene quality](choosing-scene-quality.md)). It is always respected: neither battery,
power saving, heat, the measurement nor the memory change it, and the scene is never kept still.
The frames are still measured, only to warn of what it costs.

## Previews

Previews and thumbnails are always drawn at Q3, whatever the screens choose: the cover the service
draws for the library, the scene previews of the app and those of the phone.

## Testing a scene

`reiwand-ctl scene bench --quality auto` starts at Q3, measures as the service does and applies
each verdict as if the scene had been out of sight at that moment. It prints each level with the
verdict that led to it and the time, then the measured GPU time against the interval with the last
verdict. `--quality q0` to `q3` measure one fixed level. With `--json` they are under `auto`.

It presents with three images so that the GPU draws one frame while the next is prepared.

## Where to see it

`reiwand-ctl state`, the app and the tray (in its closed "Statistics" section) show the measured
class, the level and why it is below Q3. They also show the GPU time measured per frame against
the interval and the last verdict.

| Field in `reiwand-ctl state` | Meaning |
|------------------------------|---------|
| `tier`, `tier_measured` | the measured class |
| `quality` (each screen) | the level |
| `quality_reason` (each screen) | why it is below Q3: `battery`, `saver`, `heat`, `slow` (measured) or `user` |
| `quality_frame_ms` | GPU time measured per frame |
| `quality_period_ms` | the interval |
| `quality_verdict` | the last verdict: `measuring`, `fits`, `lower`, `room` or `lowest` |

The `MEASURED` column of `reiwand-ctl quality` shows the measurement too.
