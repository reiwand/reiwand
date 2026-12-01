# Quality levels and the budget

On this page: the automatic level, the level the user chooses and the hard budget.

## The automatic level

`playback.quality` has two modes, `auto` (the factory value) and a fixed `q0` to `q3`. Under
`auto` the desktop daemon and the phone run the same guide (`Guide` in
`crates/reiwand-scene/src/guide.rs`), which only measures; the level shown never changes while the
scene is in sight. It keeps the GPU times of the last 32 frames and, from the 12th on, averages
those between half and twice their median against the frame interval of the rate the scene plays
at (the user's cap or the display rate). Its verdict is `measuring` before the 12th frame, `lower`
once the average stays over 85 % of the interval for 2 seconds, `still` once it stays over twice
the interval at `q0` for 2 seconds, `room` once it stays under half of it for 6 seconds while a
rise is allowed (under `auto`, not on battery on the desktop, without power saving and below the
ceiling), and `fits` otherwise; `lower` and `still` hold until the guide starts again. Frames drawn
while the output is covered never count.

The verdict is applied only at a moment nobody sees the scene: on the desktop when its output stops
being active or gets covered (paused by the user, `pause.when_locked`, `pause.on_battery`, a
covering window); on the phone when the wallpaper is hidden; and at the next load. Then
`Remembered::settle` (`crates/reiwand-scene/src/guide/remembered.rs`) moves the remembered level:
`lower` sets it one step under the level shown (and, when the last change was a step up, makes
that lower level the ceiling, so the level that choked is not tried again), `room` steps it up once
when the level shown is the remembered one and under its ceiling, and `still` keeps the scene at
`poster_time` (with the notice of a still scene, `quality_auto` is `still`) until it is loaded
again. A new guide starts after each change. Every change is logged at info level with the old and
new level, the ceiling, the verdict and the thresholds.

The remembered level, ceiling and whether the last change was a step up are kept per graphics card
(adapter and driver from the calibration) and per scene (package id, else path) in
`$XDG_STATE_HOME/reiwand/quality.json` on the desktop and in `quality.json` of the app files on the
phone. A first load starts at `q3`. A new driver of a card forgets the levels of that card; the file
keeps at most 8 cards and 1024 scenes, dropping the oldest.

The power state gives a ceiling over the remembered level (`Budget::limit`): `q2` on battery
(`battery`), `q1` with power saving (`saver`), one step lower while warm and `q0` while hot
(`heat`), and never above the `cap` of the package. It too reaches the scene only at the next
unseen moment, without touching the remembered level. The reason is `slow` when the remembered
level is below that ceiling. Only the frame rate follows the power state at once; it never depends
on the level (60 on battery unless the user sets another cap). The cost model gives no level: it
sets the rate of light scenes, the warnings and, on the desktop, keeps still a scene whose estimate
at `q0` is over the budget of the tier.

A still scene links its scripts too: it is drawn again every 0.5 s until they first answer and then
rests with what they returned, and it keeps them when it plays again; on the phone the cost model
never stops a scene, only the model triangle limit and the measurement do.

The phone settings, the app, the tray and `reiwand-ctl quality` (from `GetState`, see `dbus.md`)
show the measured average against the interval and the verdict. `--quality auto` of
`reiwand-ctl scene bench` and `--level auto` of the phone bench start at `q3`, apply each verdict as
at an unseen moment, and report under `auto`: `start`, `levels` (time, level and verdict of each
change), `frame_ms`, `period_ms`, `verdict`, `still` and `ceiling`. It presents through three
swapchain images (latency 2), so the GPU draws a frame while the next one is recorded.
`GetState().outputs[x].quality` and `quality_reason` tell the level and why it is below the
highest; the app, the tray and the phone show both, translated.

Previews are drawn at `q3` whatever the choice: the outputs of the app named `preview:`, the scene
covers the daemon draws for the library and the previews of the phone.

## The quality the user chooses

`q0` to `q3` fix the level. It always holds, also on battery, with power saving, while the device
is warm and when the scene costs more than the tier holds; the guide, the memory and the ceilings
never touch it, and it never keeps a scene still. Only the frame rate still follows the tier, the
power source and the temperature, so a heavy scene shows fewer frames a second instead of fewer
details. `playback.lowest_below_percent` acts as a fixed `q0` while it holds. The reason is then
`user`, and when the frames measured at the chosen level take more than 85 % of their interval
(before 12 frames are measured: when the level costs more than the budget of the tier) the app
(next to the quality choice in the settings and on each screen that shows the scene), the tray
(which keeps the level, the class, the GPU time and the verdict as label and value pairs in a
closed "Statistics" section, and shows the warning outside it), the phone (under its quality
setting) and `reiwand-ctl quality` and `reiwand-ctl state` warn: the measured time against the
interval and the rate it allows (or the cost against the budget), that frames may drop and battery
use rise, and whether the automatic choice would lower the level or keep the scene still. Frames
measured to fit silence the estimate. Only the automatic choice stops a scene: a scene over budget
even at the lowest level (on the desktop), one measured far too slow there, or with more model
triangles than the tier draws, stays at `poster_time` under `auto` and plays at the chosen level
under `q0` to `q3` ("Play anyway" sets `q0`); clients say so too, and for a scene heavy only in
model triangles, whose cost fits, they warn that it draws more model triangles than the device
holds and that the automatic choice would keep it still. Only the hard limits that protect memory
and the driver stay with every choice: the model data and triangles a scene may load, texture
sizes, and the effects left out by the hard budget below or after they stopped the GPU, which the
warning counts. The phone keeps its own value, and stopping on battery saver or at a critical
temperature still stops it.

## The hard budget

Every view of a scene also holds a hard budget, whatever the quality level: each effect use, built
in or packaged, does its units (at the highest level, four times for an effect with a `state`, which
may run four steps a frame) times the share it covers times the megapixels drawn, at least half a
unit, and the uses together may do at most 2 000, 4 000, 8 000 or 16 000 of those units a frame on
the four tiers; at most 16 uses with a `state` may run in a scene. The engine adds the uses in the
order of the layers, a group before its layers, and leaves out each use that does not fit with
`the effect <id> on <layer> was left out: the effects of the scene would do more than <limit> units
of work a frame on this GPU` (or `... the scene has more than 16 effects that keep a state`). When
the scene loads, before it builds anything, it leaves out only the uses that cannot fit at any size
(past the 16 stateful uses, or past the limit at half a unit each), so a package effect whose uses
are all left out is never built; it counts the work whenever the size a view draws at changes, at
that size and over the part of the canvas the screen shows, so a large canvas shown on a small
output keeps the effects that fit there. The state textures of all uses together may hold at most
512 MiB, beside the 512 MiB of textures a frame may borrow; a use whose state would go past it is
left out with `its state textures would take the scene past 512 MiB`. A frame may borrow at most
512 MiB of textures, or four full frames of the output if that is more, and a view holds at most
1 GiB of textures in all, or its states, its cached layers and its target plus the frame's share
and two full frames more if that is more (so an 8K output keeps its effects): before it makes
another texture it drops the ones it used longest ago, then the cached layers this frame has not
drawn, and a use whose texture still does not fit is left out with `its textures would take more
than the <n> MiB of textures this view may hold` (or `... a frame may borrow`). Layers draw into textures
whose sides grow in steps of an eighth of a power of two (at least 64 pixels), so a zooming layer
reuses a few sizes. The first pass that writes a target of a package effect clears
it as it draws instead of in a pass of its own, and an adjustment layer reads what is below it
directly instead of a copy. `reiwand-ctl scene bench` prints these notes after its
numbers.
